# Записи 846001–847000

[По модулям](README.md) · [Предыдущий том](symbols-0846.md) · [Следующий том](symbols-0848.md)

<a id="sym-846001"></a>

## UAvaSequenceActorFactory::GetAssetFromActorInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Player/AvaSequenceActorFactory.cpp, строка 60 · function

```
UObject * UAvaSequenceActorFactory::GetAssetFromActorInstance(AActor * InActorInstance)
```

AST · строки 60–67

```
62 Если (AAvaSequenceActor* SequenceActor = Cast<AAvaSequenceActor>(InActorInstance))
64   Возвращает SequenceActor->GetSequence()
66 Возвращает nullptr
```

<a id="sym-846002"></a>

## UAvaSequenceActorFactory::GetDefaultActorLabel

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Player/AvaSequenceActorFactory.cpp, строка 69 · function

```
FString UAvaSequenceActorFactory::GetDefaultActorLabel(UObject * InAsset) const
```

AST · строки 69–76

```
71 Если (UAvaSequence* Sequence = Cast<UAvaSequence>(InAsset))
73   Возвращает Sequence->GetLabel().ToString()
75 Возвращает Super::GetDefaultActorLabel(InAsset)
```

<a id="sym-846003"></a>

## UAvaSequenceActorFactory::UAvaSequenceActorFactory

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Player/AvaSequenceActorFactory.h, строка 14 · prototype

```
UAvaSequenceActorFactory::UAvaSequenceActorFactory()
```

[Разбор связанной реализации](symbols-0846.md#sym-845998)

<a id="sym-846004"></a>

## UAvaSequenceActorFactory::CanCreateActorFrom

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Player/AvaSequenceActorFactory.h, строка 18 · prototype

```
bool UAvaSequenceActorFactory::CanCreateActorFrom(const FAssetData & InAssetData,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0846.md#sym-845999)

Комментарий исходника

```
~ Begin UActorFactory
```

<a id="sym-846005"></a>

## UAvaSequenceActorFactory::SpawnActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Player/AvaSequenceActorFactory.h, строка 19 · prototype

```
AActor * UAvaSequenceActorFactory::SpawnActor(UObject * InAsset,ULevel * InLevel,const FTransform & InTransform,const FActorSpawnParameters & InSpawnParams)
```

[Разбор связанной реализации](symbols-0846.md#sym-846000)

<a id="sym-846006"></a>

## UAvaSequenceActorFactory::GetAssetFromActorInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Player/AvaSequenceActorFactory.h, строка 20 · prototype

```
UObject * UAvaSequenceActorFactory::GetAssetFromActorInstance(AActor * InActorInstance)
```

[Разбор связанной реализации](symbols-0847.md#sym-846001)

<a id="sym-846007"></a>

## UAvaSequenceActorFactory::GetDefaultActorLabel

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Player/AvaSequenceActorFactory.h, строка 21 · prototype

```
FString UAvaSequenceActorFactory::GetDefaultActorLabel(UObject * InAsset) const
```

[Разбор связанной реализации](symbols-0847.md#sym-846002)

<a id="sym-846008"></a>

## FAvaActorSubobjectSchema::GetParentObject

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Schemas/AvaActorSubobjectSchema.cpp, строка 6 · function

```
UObject * FAvaActorSubobjectSchema::GetParentObject(UObject * InObject) const
```

AST · строки 6–13

```
8 Если (InObject)
10   Возвращает InObject->GetTypedOuter<AActor>()
12 Возвращает nullptr
```

<a id="sym-846009"></a>

## FAvaActorSubobjectSchema::GetRelevancy

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Schemas/AvaActorSubobjectSchema.cpp, строка 15 · function

```
UE::Sequencer::FObjectSchemaRelevancy FAvaActorSubobjectSchema::GetRelevancy(const UObject * InObject) const
```

Возвращает результат UE::Sequencer::FObjectSchemaRelevancy с аргументами nullptr, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–19

```
18 Возвращает UE::Sequencer::FObjectSchemaRelevancy(nullptr, 1)
```

<a id="sym-846010"></a>

## FAvaActorSubobjectSchema::ExtendObjectBindingMenu

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Schemas/AvaActorSubobjectSchema.cpp, строка 21 · function

```
TSharedPtr<FExtender> FAvaActorSubobjectSchema::ExtendObjectBindingMenu(TSharedRef<FUICommandList> InCommandList,TWeakPtr<ISequencer> InSequencerWeak,TConstArrayView<UObject * > InContextSensitiveObjects) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 21–26

```
25 Возвращает nullptr
```

<a id="sym-846011"></a>

## FAvaActorSubobjectSchema::GetParentObject

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Schemas/AvaActorSubobjectSchema.h, строка 11 · prototype

```
UObject * FAvaActorSubobjectSchema::GetParentObject(UObject * InObject) const
```

[Разбор связанной реализации](symbols-0847.md#sym-846008)

Комментарий исходника

```
~ Begin IObjectSchema
```

<a id="sym-846012"></a>

## FAvaActorSubobjectSchema::GetRelevancy

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Schemas/AvaActorSubobjectSchema.h, строка 12 · prototype

```
UE::Sequencer::FObjectSchemaRelevancy FAvaActorSubobjectSchema::GetRelevancy(const UObject * InObject) const
```

[Разбор связанной реализации](symbols-0847.md#sym-846009)

<a id="sym-846013"></a>

## FAvaActorSubobjectSchema::ExtendObjectBindingMenu

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Schemas/AvaActorSubobjectSchema.h, строка 13 · prototype

```
TSharedPtr<FExtender> FAvaActorSubobjectSchema::ExtendObjectBindingMenu(TSharedRef<FUICommandList> InCommandList,TWeakPtr<ISequencer> InSequencerWeak,TConstArrayView<UObject * > InContextSensitiveObjects) const
```

[Разбор связанной реализации](symbols-0847.md#sym-846010)

<a id="sym-846014"></a>

## FAvaSequenceItem::FAvaSequenceItem

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/AvaSequenceItem.cpp, строка 16 · function

```
FAvaSequenceItem::FAvaSequenceItem(UAvaSequence * InSequence,const TSharedPtr<FAvaSequencer> & InSequencer)
```

AST · строки 16–20

```
17 Инициализирует — : SequencerWeak(InSequencer) , SequenceWeak(InSequence)
19 Пустое тело функции.
```

<a id="sym-846015"></a>

## FAvaSequenceItem::GetSequence

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/AvaSequenceItem.cpp, строка 22 · function

```
UAvaSequence * FAvaSequenceItem::GetSequence() const
```

Возвращает результат SequenceWeak.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает SequenceWeak.Get()
```

<a id="sym-846016"></a>

## FAvaSequenceItem::GetDisplayNameText

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/AvaSequenceItem.cpp, строка 27 · function

```
FText FAvaSequenceItem::GetDisplayNameText() const
```

AST · строки 27–34

```
29 Если (SequenceWeak.IsValid())
31   Возвращает SequenceWeak->GetDisplayName()
33 Возвращает FText::GetEmpty()
```

<a id="sym-846017"></a>

## FAvaSequenceItem::GetIconBrush

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/AvaSequenceItem.cpp, строка 36 · function

```
const FSlateBrush * FAvaSequenceItem::GetIconBrush() const
```

AST · строки 36–39

```
38 Возвращает FAppStyle::Get().GetBrush("LevelEditor.OpenCinematic")
```

<a id="sym-846018"></a>

## FAvaSequenceItem::GetLabel

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/AvaSequenceItem.cpp, строка 41 · function

```
FName FAvaSequenceItem::GetLabel() const
```

AST · строки 41–44

```
43 Возвращает SequenceWeak.IsValid() ? SequenceWeak->GetLabel() : NAME_None
```

<a id="sym-846019"></a>

## FAvaSequenceItem::CanRelabel

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/AvaSequenceItem.cpp, строка 46 · function

```
bool FAvaSequenceItem::CanRelabel(const FText & InText,FText & OutErrorMessage) const
```

AST · строки 46–85

```
48 Если (!SequenceWeak.IsValid())
50   Записывает в OutErrorMessage значение LOCTEXT("SequenceInvalid", "The sequence is in an invalid state")
51   Возвращает false
54 Объявляет — const FString NewLabel = InText.ToString();
57 Если (SequenceWeak->GetLabel() == *NewLabel)
59   Возвращает true
62 Если (NewLabel != SlugStringForValidName(NewLabel))
64   Объявляет — const FString InvalidCharacters = INVALID_OBJECTNAME_CHARACTERS;
65   Объявляет — FString FoundInvalidCharacters;
68   Цикл — for (int32 StringIndex = 0; StringIndex < InvalidCharacters.Len(); ++StringIndex)
70     Объявляет — const FString CurrentInvalidCharacter = InvalidCharacters.Mid(StringIndex, 1);
71     Если (NewLabel.Contains(CurrentInvalidCharacter))
73       Обновляет FoundInvalidCharacters операцией += с CurrentInvalidCharacter
77   Записывает в OutErrorMessage значение FText::Format(LOCTEXT("NameContainsInvalidCharacters" , "The object name may not contain the following characters:  {0}") , FText::FromString(FoundInvalidCharacters))
81   Возвращает false
84 Возвращает true
```

<a id="sym-846020"></a>

## FAvaSequenceItem::Relabel

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/AvaSequenceItem.cpp, строка 87 · function

```
void FAvaSequenceItem::Relabel(const FName InLabel)
```

AST · строки 87–98

```
89 Объявляет — UAvaSequence* const Sequence = SequenceWeak.Get();
90 Если (!Sequence)
92   Завершает вызов без значения
95 Объявляет — const FScopedTransaction Transaction(LOCTEXT("RelabelSequence", "Relabel Sequence"));
96 Вызывает Sequence->Modify()
97 Вызывает Sequence->SetLabel(InLabel)
```

<a id="sym-846021"></a>

## FAvaSequenceItem::RequestRelabel

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/AvaSequenceItem.cpp, строка 100 · function

```
void FAvaSequenceItem::RequestRelabel()
```

Передаёт управление Broadcast с аргументами OnRelabel. Сам вызов записан как отдельная инструкция.

AST · строки 100–103

```
102 Вызывает Broadcast(OnRelabel)
```

<a id="sym-846022"></a>

## FAvaSequenceItem::GetSequenceStatus

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/AvaSequenceItem.cpp, строка 105 · function

```
bool FAvaSequenceItem::GetSequenceStatus(EMovieScenePlayerStatus::Type * OutStatus,FFrameTime * OutCurrentFrame,FFrameTime * OutTotalFrames) const
```

AST · строки 105–144

```
109 Если (!SequencerWeak.IsValid() || !SequenceWeak.IsValid())
111   Возвращает false
114 Объявляет — const IAvaSequencerProvider& Provider = SequencerWeak.Pin()->GetProvider();
115 Объявляет — IAvaSequencePlaybackObject* const PlaybackObject = Provider.GetPlaybackObject();
117 Если (!PlaybackObject)
119   Возвращает false
122 Объявляет — UAvaSequencePlayer* const Player = PlaybackObject->GetSequencePlayer(SequenceWeak.Get());
123 Если (!Player)
125   Возвращает false
128 Если (OutStatus)
130   Записывает в *OutStatus значение Player->GetPlaybackStatus()
133 Если (OutCurrentFrame)
135   Записывает в *OutCurrentFrame значение Player->GetCurrentTime().ConvertTo(Player->GetDisplayRate())
138 Если (OutTotalFrames)
140   Записывает в *OutTotalFrames значение Player->GetDuration().ConvertTo(Player->GetDisplayRate())
143 Возвращает true
```

<a id="sym-846023"></a>

## FAvaSequenceItem::RefreshChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/AvaSequenceItem.cpp, строка 146 · function

```
void FAvaSequenceItem::RefreshChildren()
```

AST · строки 146–198

```
148 Если (!SequenceWeak.IsValid())
150   Вызывает Children.Reset()
151   Завершает вызов без значения
154 Объявляет — const TSet<TWeakObjectPtr<UAvaSequence>> ChildSequences(SequenceWeak->GetChildren());
156 Объявляет — TSet<TWeakObjectPtr<UAvaSequence>> SeenSequences;
157 Вызывает SeenSequences.Reserve(ChildSequences.Num())
160 Цикл — for (TArray<FAvaSequenceItemPtr>::TIterator Iter(Children); Iter; ++Iter)
162   Объявляет — const FAvaSequenceItemPtr Item = *Iter;
164   Если (!Item.IsValid())
166     Вызывает Iter.RemoveCurrent()
167     Переходит к следующей итерации — continue;
170   Объявляет — TWeakObjectPtr<UAvaSequence> Sequence = Item->GetSequence();
172   Если (Sequence.IsValid() && ChildSequences.Contains(Sequence))
174     Вызывает SeenSequences.Add(Sequence)
176   Иначе
178     Вызывает Iter.RemoveCurrent()
184 Объявляет — TSharedPtr<FAvaSequenceItem> This = SharedThis(this);
185 Объявляет — TArray<TWeakObjectPtr<UAvaSequence>> NewSequences = ChildSequences.Difference(SeenSequences).Array();
187 Вызывает Children.Reserve(Children.Num() + NewSequences.Num())
189 Объявляет — const TSharedPtr<FAvaSequencer> Sequencer = SequencerWeak.Pin();
190 Вызывает check(Sequencer.IsValid())
192 Перебор — for (const TWeakObjectPtr<UAvaSequence>& Sequence : NewSequences)
194   Объявляет — TSharedPtr<FAvaSequenceItem> NewItem = MakeShared<FAvaSequenceItem>(Sequence.Get(), Sequencer);
195   Вызывает Children.Add(NewItem)
```

<a id="sym-846024"></a>

## FAvaSequenceItem::GetChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/AvaSequenceItem.cpp, строка 200 · function

```
const TArray<FAvaSequenceItemPtr> & FAvaSequenceItem::GetChildren() const
```

Границы Ctags · строки 200–203

```
202 Возвращает Children
```

<a id="sym-846025"></a>

## FAvaSequenceItem::OnCanAcceptDrop

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/AvaSequenceItem.cpp, строка 205 · function

```
TOptional<EItemDropZone> FAvaSequenceItem::OnCanAcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone)
```

AST · строки 205–212

```
207 Если (TSharedPtr<FAvaSequenceItemDragDropOp> SequenceItemDragDropOp = InDragDropEvent.GetOperationAs<FAvaSequenceItemDragDropOp>())
209   Возвращает SequenceItemDragDropOp->OnCanDropItem(SharedThis(this))
211 Возвращает TOptional<EItemDropZone>()
```

<a id="sym-846026"></a>

## FAvaSequenceItem::OnAcceptDrop

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/AvaSequenceItem.cpp, строка 214 · function

```
FReply FAvaSequenceItem::OnAcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone)
```

AST · строки 214–221

```
216 Если (TSharedPtr<FAvaSequenceItemDragDropOp> SequenceItemDragDropOp = InDragDropEvent.GetOperationAs<FAvaSequenceItemDragDropOp>())
218   Возвращает SequenceItemDragDropOp->OnDropOnItem(SharedThis(this))
220 Возвращает FReply::Unhandled()
```

<a id="sym-846027"></a>

## FAvaSequenceItem::OnDragDetected

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/AvaSequenceItem.cpp, строка 223 · function

```
FReply FAvaSequenceItem::OnDragDetected(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 223–231

```
225 Объявляет — UAvaSequenceActorFactory* SequenceActorFactory;
226 Если (GEditor && GEditor->ActorFactories.FindItemByClass(&SequenceActorFactory))
228   Возвращает FReply::Handled().BeginDragDrop(FAvaSequenceItemDragDropOp::New(SharedThis(this), SequenceActorFactory))
230 Возвращает FReply::Unhandled()
```

<a id="sym-846028"></a>

## FAvaSequenceItem::FAvaSequenceItem

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/AvaSequenceItem.h, строка 14 · prototype

```
FAvaSequenceItem::FAvaSequenceItem(UAvaSequence * InSequence,const TSharedPtr<FAvaSequencer> & InSequencer)
```

[Разбор связанной реализации](symbols-0847.md#sym-846014)

<a id="sym-846029"></a>

## FAvaSequenceItem::GetSequence

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/AvaSequenceItem.h, строка 17 · prototype

```
UAvaSequence * FAvaSequenceItem::GetSequence() const
```

[Разбор связанной реализации](symbols-0847.md#sym-846015)

Комментарий исходника

```
~ Begin IAvaSequenceItem
```

<a id="sym-846030"></a>

## FAvaSequenceItem::GetDisplayNameText

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/AvaSequenceItem.h, строка 18 · prototype

```
FText FAvaSequenceItem::GetDisplayNameText() const
```

[Разбор связанной реализации](symbols-0847.md#sym-846016)

<a id="sym-846031"></a>

## FAvaSequenceItem::GetIconBrush

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/AvaSequenceItem.h, строка 19 · prototype

```
const FSlateBrush * FAvaSequenceItem::GetIconBrush() const
```

[Разбор связанной реализации](symbols-0847.md#sym-846017)

<a id="sym-846032"></a>

## FAvaSequenceItem::GetLabel

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/AvaSequenceItem.h, строка 20 · prototype

```
FName FAvaSequenceItem::GetLabel() const
```

[Разбор связанной реализации](symbols-0847.md#sym-846018)

<a id="sym-846033"></a>

## FAvaSequenceItem::CanRelabel

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/AvaSequenceItem.h, строка 21 · prototype

```
bool FAvaSequenceItem::CanRelabel(const FText & InText,FText & OutErrorMessage) const
```

[Разбор связанной реализации](symbols-0847.md#sym-846019)

<a id="sym-846034"></a>

## FAvaSequenceItem::Relabel

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/AvaSequenceItem.h, строка 22 · prototype

```
void FAvaSequenceItem::Relabel(const FName InLabel)
```

[Разбор связанной реализации](symbols-0847.md#sym-846020)

<a id="sym-846035"></a>

## FAvaSequenceItem::RequestRelabel

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/AvaSequenceItem.h, строка 23 · prototype

```
void FAvaSequenceItem::RequestRelabel()
```

[Разбор связанной реализации](symbols-0847.md#sym-846021)

<a id="sym-846036"></a>

## FAvaSequenceItem::GetOnRelabel

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/AvaSequenceItem.h, строка 24 · function

```
TAvaSequenceItemDelegate<FSimpleMulticastDelegate> & FAvaSequenceItem::GetOnRelabel()
```

Границы Ctags · строки 24–24

```
24 Возвращает OnRelabel
```

<a id="sym-846037"></a>

## FAvaSequenceItem::GetSequenceStatus

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/AvaSequenceItem.h, строка 25 · prototype

```
bool FAvaSequenceItem::GetSequenceStatus(EMovieScenePlayerStatus::Type * OutStatus,FFrameTime * OutCurrentFrame,FFrameTime * OutTotalFrames) const
```

[Разбор связанной реализации](symbols-0847.md#sym-846022)

<a id="sym-846038"></a>

## FAvaSequenceItem::RefreshChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/AvaSequenceItem.h, строка 26 · prototype

```
void FAvaSequenceItem::RefreshChildren()
```

[Разбор связанной реализации](symbols-0847.md#sym-846023)

<a id="sym-846039"></a>

## FAvaSequenceItem::GetChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/AvaSequenceItem.h, строка 27 · prototype

```
const TArray<FAvaSequenceItemPtr> & FAvaSequenceItem::GetChildren() const
```

[Разбор связанной реализации](symbols-0847.md#sym-846024)

<a id="sym-846040"></a>

## FAvaSequenceItem::OnCanAcceptDrop

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/AvaSequenceItem.h, строка 28 · prototype

```
TOptional<EItemDropZone> FAvaSequenceItem::OnCanAcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone)
```

[Разбор связанной реализации](symbols-0847.md#sym-846025)

<a id="sym-846041"></a>

## FAvaSequenceItem::OnAcceptDrop

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/AvaSequenceItem.h, строка 29 · prototype

```
FReply FAvaSequenceItem::OnAcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone)
```

[Разбор связанной реализации](symbols-0847.md#sym-846026)

<a id="sym-846042"></a>

## FAvaSequenceItem::OnDragDetected

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/AvaSequenceItem.h, строка 30 · prototype

```
FReply FAvaSequenceItem::OnDragDetected(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0847.md#sym-846027)

<a id="sym-846043"></a>

## FAvaSequenceNameColumn::GetColumnDisplayNameText

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/Columns/AvaSequenceNameColumn.cpp, строка 8 · function

```
FText FAvaSequenceNameColumn::GetColumnDisplayNameText() const
```

Возвращает результат LOCTEXT с аргументами "SequenceName_Name", "Label". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8–11

```
10 Возвращает LOCTEXT("SequenceName_Name", "Label")
```

<a id="sym-846044"></a>

## FAvaSequenceNameColumn::GetColumnToolTipText

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/Columns/AvaSequenceNameColumn.cpp, строка 13 · function

```
FText FAvaSequenceNameColumn::GetColumnToolTipText() const
```

Возвращает результат LOCTEXT с аргументами "SequenceName_ToolTip", "The label of the Sequence". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает LOCTEXT("SequenceName_ToolTip", "The label of the Sequence")
```

<a id="sym-846045"></a>

## FAvaSequenceNameColumn::ConstructHeaderRowColumn

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/Columns/AvaSequenceNameColumn.cpp, строка 18 · function

```
SHeaderRow::FColumn::FArguments FAvaSequenceNameColumn::ConstructHeaderRowColumn()
```

AST · строки 18–27

```
20 Возвращает SHeaderRow::Column(GetColumnId()) .DefaultLabel(GetColumnDisplayNameText()) .DefaultTooltip(GetColumnToolTipText()) .FillWidth(0.5f) .ShouldGenerateWidget(true) .VAlignCell(EVerticalAlignment::VAlign_Center)
```

<a id="sym-846046"></a>

## FAvaSequenceNameColumn::ConstructRowWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/Columns/AvaSequenceNameColumn.cpp, строка 29 · function

```
TSharedRef<SWidget> FAvaSequenceNameColumn::ConstructRowWidget(const FAvaSequenceItemPtr & InItem,const TSharedPtr<SAvaSequenceItemRow> & InRow)
```

Возвращает результат SNew с аргументами SAvaSequenceName, InItem, InRow. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает SNew(SAvaSequenceName, InItem, InRow)
```

<a id="sym-846047"></a>

## FAvaSequenceNameColumn::UE_AVA_INHERITS

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/Columns/AvaSequenceNameColumn.h, строка 10 · prototype

```
FAvaSequenceNameColumn::UE_AVA_INHERITS(FAvaSequenceNameColumn,IAvaSequenceColumn)
```

[Одноимённые определения макроса](macros.md#macro-1898)

<a id="sym-846048"></a>

## FAvaSequenceNameColumn::GetColumnDisplayNameText

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/Columns/AvaSequenceNameColumn.h, строка 13 · prototype

```
FText FAvaSequenceNameColumn::GetColumnDisplayNameText() const
```

[Разбор связанной реализации](symbols-0847.md#sym-846043)

Комментарий исходника

```
~ Begin IAvaSequenceColumn
```

<a id="sym-846049"></a>

## FAvaSequenceNameColumn::GetColumnToolTipText

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/Columns/AvaSequenceNameColumn.h, строка 14 · prototype

```
FText FAvaSequenceNameColumn::GetColumnToolTipText() const
```

[Разбор связанной реализации](symbols-0847.md#sym-846044)

<a id="sym-846050"></a>

## FAvaSequenceNameColumn::ConstructHeaderRowColumn

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/Columns/AvaSequenceNameColumn.h, строка 15 · prototype

```
SHeaderRow::FColumn::FArguments FAvaSequenceNameColumn::ConstructHeaderRowColumn()
```

[Разбор связанной реализации](symbols-0847.md#sym-846045)

<a id="sym-846051"></a>

## FAvaSequenceNameColumn::ConstructRowWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/Columns/AvaSequenceNameColumn.h, строка 16 · prototype

```
TSharedRef<SWidget> FAvaSequenceNameColumn::ConstructRowWidget(const FAvaSequenceItemPtr & InItem,const TSharedPtr<SAvaSequenceItemRow> & InRow)
```

[Разбор связанной реализации](symbols-0847.md#sym-846046)

<a id="sym-846052"></a>

## FAvaSequenceStatusColumn::GetColumnDisplayNameText

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/Columns/AvaSequenceStatusColumn.cpp, строка 9 · function

```
FText FAvaSequenceStatusColumn::GetColumnDisplayNameText() const
```

Возвращает результат LOCTEXT с аргументами "SequenceStatus_Name", "Status". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9–12

```
11 Возвращает LOCTEXT("SequenceStatus_Name", "Status")
```

<a id="sym-846053"></a>

## FAvaSequenceStatusColumn::GetColumnToolTipText

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/Columns/AvaSequenceStatusColumn.cpp, строка 14 · function

```
FText FAvaSequenceStatusColumn::GetColumnToolTipText() const
```

Возвращает результат LOCTEXT с аргументами "SequenceStatus_ToolTip", "The status of the Sequence, if playing". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает LOCTEXT("SequenceStatus_ToolTip", "The status of the Sequence, if playing")
```

<a id="sym-846054"></a>

## FAvaSequenceStatusColumn::ConstructHeaderRowColumn

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/Columns/AvaSequenceStatusColumn.cpp, строка 19 · function

```
SHeaderRow::FColumn::FArguments FAvaSequenceStatusColumn::ConstructHeaderRowColumn()
```

AST · строки 19–27

```
21 Возвращает SHeaderRow::Column(GetColumnId()) .DefaultLabel(GetColumnDisplayNameText()) .DefaultTooltip(GetColumnToolTipText()) .FillWidth(0.5f) .VAlignCell(EVerticalAlignment::VAlign_Center)
```

<a id="sym-846055"></a>

## FAvaSequenceStatusColumn::ConstructRowWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/Columns/AvaSequenceStatusColumn.cpp, строка 29 · function

```
TSharedRef<SWidget> FAvaSequenceStatusColumn::ConstructRowWidget(const FAvaSequenceItemPtr & InItem,const TSharedPtr<SAvaSequenceItemRow> & InRow)
```

AST · строки 29–36

```
31 Возвращает SNew(SBox) .Padding(5.f, 2.f, 5.f, 2.f) [ SNew(SAvaSequenceStatus, InItem, InRow) ]
```

<a id="sym-846056"></a>

## FAvaSequenceStatusColumn::UE_AVA_INHERITS

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/Columns/AvaSequenceStatusColumn.h, строка 10 · prototype

```
FAvaSequenceStatusColumn::UE_AVA_INHERITS(FAvaSequenceStatusColumn,IAvaSequenceColumn)
```

[Одноимённые определения макроса](macros.md#macro-1898)

<a id="sym-846057"></a>

## FAvaSequenceStatusColumn::GetColumnDisplayNameText

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/Columns/AvaSequenceStatusColumn.h, строка 13 · prototype

```
FText FAvaSequenceStatusColumn::GetColumnDisplayNameText() const
```

[Разбор связанной реализации](symbols-0847.md#sym-846052)

Комментарий исходника

```
~ Begin IAvaSequenceColumn
```

<a id="sym-846058"></a>

## FAvaSequenceStatusColumn::GetColumnToolTipText

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/Columns/AvaSequenceStatusColumn.h, строка 14 · prototype

```
FText FAvaSequenceStatusColumn::GetColumnToolTipText() const
```

[Разбор связанной реализации](symbols-0847.md#sym-846053)

<a id="sym-846059"></a>

## FAvaSequenceStatusColumn::ConstructHeaderRowColumn

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/Columns/AvaSequenceStatusColumn.h, строка 15 · prototype

```
SHeaderRow::FColumn::FArguments FAvaSequenceStatusColumn::ConstructHeaderRowColumn()
```

[Разбор связанной реализации](symbols-0847.md#sym-846054)

<a id="sym-846060"></a>

## FAvaSequenceStatusColumn::ConstructRowWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/Columns/AvaSequenceStatusColumn.h, строка 16 · prototype

```
TSharedRef<SWidget> FAvaSequenceStatusColumn::ConstructRowWidget(const FAvaSequenceItemPtr & InItem,const TSharedPtr<SAvaSequenceItemRow> & InRow)
```

[Разбор связанной реализации](symbols-0847.md#sym-846055)

<a id="sym-846061"></a>

## IAvaSequenceColumn::UE_AVA_INHERITS

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/Columns/IAvaSequenceColumn.h, строка 14 · prototype

```
IAvaSequenceColumn::UE_AVA_INHERITS(IAvaSequenceColumn,IAvaTypeCastable)
```

[Одноимённые определения макроса](macros.md#macro-1898)

<a id="sym-846062"></a>

## IAvaSequenceColumn::GetColumnId

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/Columns/IAvaSequenceColumn.h, строка 16 · function

```
FName IAvaSequenceColumn::GetColumnId() const
```

AST · строки 16–16

```
16 Возвращает GetTypeId().ToName()
```

<a id="sym-846063"></a>

## IAvaSequenceColumn::GetColumnDisplayNameText

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/Columns/IAvaSequenceColumn.h, строка 18 · prototype

```
FText IAvaSequenceColumn::GetColumnDisplayNameText() const
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-846064"></a>

## IAvaSequenceColumn::GetColumnToolTipText

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/Columns/IAvaSequenceColumn.h, строка 20 · prototype

```
FText IAvaSequenceColumn::GetColumnToolTipText() const
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-846065"></a>

## IAvaSequenceColumn::ConstructHeaderRowColumn

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/Columns/IAvaSequenceColumn.h, строка 22 · prototype

```
SHeaderRow::FColumn::FArguments IAvaSequenceColumn::ConstructHeaderRowColumn()
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-846066"></a>

## IAvaSequenceColumn::ConstructRowWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/Columns/IAvaSequenceColumn.h, строка 24 · prototype

```
TSharedRef<SWidget> IAvaSequenceColumn::ConstructRowWidget(const FAvaSequenceItemPtr & InItem,const TSharedPtr<SAvaSequenceItemRow> & InRow)
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-846067"></a>

## SAvaSequenceName::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/Columns/Widgets/SAvaSequenceName.cpp, строка 11 · function

```
void SAvaSequenceName::Construct(const FArguments & InArgs,const FAvaSequenceItemPtr & InItem,const TSharedPtr<SAvaSequenceItemRow> & InRow)
```

AST · строки 11–39

```
13 Записывает в ItemWeak значение InItem
15 Вызывает InItem->GetOnRelabel().AddListener(FSimpleDelegate::CreateRaw(this, &SAvaSequenceName::BeginRename))
17 Вызывает SetToolTipText(TAttribute<FText>::CreateSP(this, &SAvaSequenceName::GetToolTipText))
19 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SExpanderArrow, InRow) .IndentAmount(8) ] + SHorizontalBox::Slot() .FillWidth(1.0f) [ SAssignNew(InlineTextBlock, SInlineEditableTextBlock) .Font(FCoreStyle::Get().GetFontStyle("NormalFont")) .Text(this, &SAvaSequenceName::GetSequenceNameText) .OnVerifyTextChanged(this, &SAvaSequenceName::OnVerifyNameTextChanged) .OnTextCommitted(this, &SAvaSequenceName::OnNameTextCommitted) .IsSelected(InRow.ToSharedRef(), &SAvaSequenceItemRow::IsSelectedExclusively) ] ]
```

<a id="sym-846068"></a>

## SAvaSequenceName::~SAvaSequenceName

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/Columns/Widgets/SAvaSequenceName.cpp, строка 41 · function

```
SAvaSequenceName::~SAvaSequenceName()
```

AST · строки 41–47

```
43 Если (ItemWeak.IsValid())
45   Вызывает ItemWeak.Pin()->GetOnRelabel().RemoveListener(this)
```

<a id="sym-846069"></a>

## SAvaSequenceName::GetSequenceNameText

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/Columns/Widgets/SAvaSequenceName.cpp, строка 49 · function

```
FText SAvaSequenceName::GetSequenceNameText() const
```

AST · строки 49–56

```
51 Если (ItemWeak.IsValid())
53   Возвращает FText::FromName(ItemWeak.Pin()->GetLabel())
55 Возвращает FText::GetEmpty()
```

<a id="sym-846070"></a>

## SAvaSequenceName::BeginRename

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/Columns/Widgets/SAvaSequenceName.cpp, строка 58 · function

```
void SAvaSequenceName::BeginRename()
```

Передаёт управление InlineTextBlock->EnterEditingMode без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 58–61

```
60 Вызывает InlineTextBlock->EnterEditingMode()
```

<a id="sym-846071"></a>

## SAvaSequenceName::OnVerifyNameTextChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/Columns/Widgets/SAvaSequenceName.cpp, строка 63 · function

```
bool SAvaSequenceName::OnVerifyNameTextChanged(const FText & InText,FText & OutErrorMessage)
```

AST · строки 63–68

```
65 Объявляет — TSharedPtr<IAvaSequenceItem> Item = ItemWeak.Pin();
66 Вызывает check(Item.IsValid())
67 Возвращает Item->CanRelabel(InText, OutErrorMessage)
```

<a id="sym-846072"></a>

## SAvaSequenceName::OnNameTextCommitted

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/Columns/Widgets/SAvaSequenceName.cpp, строка 70 · function

```
void SAvaSequenceName::OnNameTextCommitted(const FText & InText,ETextCommit::Type InCommitInfo)
```

AST · строки 70–75

```
72 Объявляет — TSharedPtr<IAvaSequenceItem> Item = ItemWeak.Pin();
73 Вызывает check(Item.IsValid())
74 Вызывает Item->Relabel(FName(InText.ToString()))
```

<a id="sym-846073"></a>

## SAvaSequenceName::GetToolTipText

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/Columns/Widgets/SAvaSequenceName.cpp, строка 77 · function

```
FText SAvaSequenceName::GetToolTipText() const
```

AST · строки 77–87

```
79 Объявляет — TSharedPtr<IAvaSequenceItem> Item = ItemWeak.Pin();
80 Вызывает check(Item.IsValid())
81 Возвращает FText::Format(LOCTEXT("SequenceNameTooltip", "Display Name: {0}\n" "Label: {1}\n\n" "Alt + Drag to add to current sequence"), Item->GetDisplayNameText(), FText::FromName(Item->GetLabel()))
```

<a id="sym-846074"></a>

## SAvaSequenceName::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/Columns/Widgets/SAvaSequenceName.h, строка 15 · function

```
SAvaSequenceName::SLATE_BEGIN_ARGS(SAvaSequenceName)
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-846075"></a>

## SAvaSequenceName::SLATE_END_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/Columns/Widgets/SAvaSequenceName.h, строка 16 · prototype

```
SAvaSequenceName::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-846076"></a>

## SAvaSequenceName::GetSequenceNameText

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/Columns/Widgets/SAvaSequenceName.h, строка 22 · prototype

```
FText SAvaSequenceName::GetSequenceNameText() const
```

[Разбор связанной реализации](symbols-0847.md#sym-846069)

<a id="sym-846077"></a>

## SAvaSequenceName::BeginRename

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/Columns/Widgets/SAvaSequenceName.h, строка 24 · prototype

```
void SAvaSequenceName::BeginRename()
```

[Разбор связанной реализации](symbols-0847.md#sym-846070)

<a id="sym-846078"></a>

## SAvaSequenceName::OnVerifyNameTextChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/Columns/Widgets/SAvaSequenceName.h, строка 26 · prototype

```
bool SAvaSequenceName::OnVerifyNameTextChanged(const FText & InText,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0847.md#sym-846071)

<a id="sym-846079"></a>

## SAvaSequenceName::OnNameTextCommitted

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/Columns/Widgets/SAvaSequenceName.h, строка 28 · prototype

```
void SAvaSequenceName::OnNameTextCommitted(const FText & InText,ETextCommit::Type InCommitInfo)
```

[Разбор связанной реализации](symbols-0847.md#sym-846072)

<a id="sym-846080"></a>

## SAvaSequenceName::GetToolTipText

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/Columns/Widgets/SAvaSequenceName.h, строка 31 · prototype

```
FText SAvaSequenceName::GetToolTipText() const
```

[Разбор связанной реализации](symbols-0847.md#sym-846073)

<a id="sym-846081"></a>

## SAvaSequenceStatus::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/Columns/Widgets/SAvaSequenceStatus.cpp, строка 13 · function

```
void SAvaSequenceStatus::Construct(const FArguments & InArgs,const FAvaSequenceItemPtr & InItem,const TSharedPtr<SAvaSequenceItemRow> & InRow)
```

AST · строки 13–38

```
17 Записывает в ItemWeak значение InItem
18 Операция — ChildSlot [ SNew(SOverlay) +SOverlay::Slot() .Padding(1.f, 1.f) [ SNew(SProgressBar) .Percent(this, &SAvaSequenceStatus::GetProgressPercent) .Visibility(EVisibility::Visible) ] +SOverlay::Slot() .Padding(1.f, 0.f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &SAvaSequenceStatus::GetProgressText) .TextStyle(&FAppStyle::GetWidgetStyle<FTextBlockStyle>("SmallText")) .Justification(ETextJustify::Type::Center) ] ]
```

<a id="sym-846082"></a>

## SAvaSequenceStatus::Tick

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/Columns/Widgets/SAvaSequenceStatus.cpp, строка 40 · function

```
void SAvaSequenceStatus::Tick(const FGeometry & InAllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 40–81

```
42 Объявляет — FAvaSequenceItemPtr Item = ItemWeak.Pin();
43 Если (Item.IsValid())
45   Объявляет — EMovieScenePlayerStatus::Type Status;
46   Записывает в bSequenceInProgress значение Item->GetSequenceStatus(&Status, &CurrentFrame, &TotalFrames)
48   Если (bSequenceInProgress)
50     Записывает в bSequenceInProgress значение true
52     Объявляет — FFormatNamedArguments Args;
53     Если (Status == EMovieScenePlayerStatus::Playing)
55       Вызывает Args.Add("Status", LOCTEXT("SequenceStatus_Playing", "Playing"))
57     Иначе
59       Вызывает Args.Add("Status", LOCTEXT("SequenceStatus_Stopped" , "Stopped"))
61     Вызывает Args.Add("Current", FText::AsNumber(CurrentFrame.GetFrame().Value))
62     Вызывает Args.Add("Total", FText::AsNumber(TotalFrames.GetFrame().Value))
64     Записывает в StatusText значение FText::Format(LOCTEXT("SequenceStatus_Text", "{Status} ({Current} / {Total})"), Args)
66     Если (!FMath::IsNearlyZero(TotalFrames.AsDecimal()))
68       Записывает в Progress значение CurrentFrame.AsDecimal() / TotalFrames.AsDecimal()
70     Иначе
72       Записывает в Progress значение 0.f
75   Иначе
77     Записывает в StatusText значение LOCTEXT("SequenceStatus_Unknown", "Not Playing")
78     Записывает в Progress значение 0.f
```

<a id="sym-846083"></a>

## SAvaSequenceStatus::GetProgressText

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/Columns/Widgets/SAvaSequenceStatus.cpp, строка 83 · function

```
FText SAvaSequenceStatus::GetProgressText() const
```

AST · строки 83–86

```
85 Возвращает StatusText
```

<a id="sym-846084"></a>

## SAvaSequenceStatus::GetProgressPercent

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/Columns/Widgets/SAvaSequenceStatus.cpp, строка 88 · function

```
TOptional<float> SAvaSequenceStatus::GetProgressPercent() const
```

AST · строки 88–91

```
90 Возвращает Progress
```

<a id="sym-846085"></a>

## SAvaSequenceStatus::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/Columns/Widgets/SAvaSequenceStatus.h, строка 17 · function

```
SAvaSequenceStatus::SLATE_BEGIN_ARGS(SAvaSequenceStatus)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-846086"></a>

## SAvaSequenceStatus::SLATE_END_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/Columns/Widgets/SAvaSequenceStatus.h, строка 18 · prototype

```
SAvaSequenceStatus::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-846087"></a>

## SAvaSequenceStatus::Tick

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/Columns/Widgets/SAvaSequenceStatus.h, строка 23 · prototype

```
void SAvaSequenceStatus::Tick(const FGeometry & InAllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0847.md#sym-846082)

Комментарий исходника

```
~ Begin SWidget
```

<a id="sym-846088"></a>

## SAvaSequenceStatus::GetProgressText

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/Columns/Widgets/SAvaSequenceStatus.h, строка 26 · prototype

```
FText SAvaSequenceStatus::GetProgressText() const
```

[Разбор связанной реализации](symbols-0847.md#sym-846083)

<a id="sym-846089"></a>

## SAvaSequenceStatus::GetProgressPercent

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/Columns/Widgets/SAvaSequenceStatus.h, строка 28 · prototype

```
TOptional<float> SAvaSequenceStatus::GetProgressPercent() const
```

[Разбор связанной реализации](symbols-0847.md#sym-846084)

<a id="sym-846090"></a>

## FAvaSequenceItemDragDropOp::New

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/DragDropOps/AvaSequenceItemDragDropOp.cpp, строка 11 · function

```
TSharedRef<FAvaSequenceItemDragDropOp> FAvaSequenceItemDragDropOp::New(const FAvaSequenceItemPtr & InSequenceItem,UActorFactory * InActorFactory)
```

AST · строки 11–16

```
13 Объявляет — TSharedRef<FAvaSequenceItemDragDropOp> DragDropOp = MakeShared<FAvaSequenceItemDragDropOp>();
14 Вызывает DragDropOp->Init(InSequenceItem, InActorFactory)
15 Возвращает DragDropOp
```

<a id="sym-846091"></a>

## FAvaSequenceItemDragDropOp::OnCanDropItem

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/DragDropOps/AvaSequenceItemDragDropOp.cpp, строка 18 · function

```
TOptional<EItemDropZone> FAvaSequenceItemDragDropOp::OnCanDropItem(FAvaSequenceItemPtr InTargetItem) const
```

AST · строки 18–34

```
20 Если (!InTargetItem.IsValid() || !SequenceItem.IsValid())
22   Возвращает TOptional<EItemDropZone>()
25 Объявляет — UAvaSequence* const Sequence = SequenceItem->GetSequence();
26 Объявляет — UAvaSequence* const TargetSequence = InTargetItem->GetSequence();
28 Если (!Sequence || !TargetSequence || Sequence == TargetSequence)
30   Возвращает TOptional<EItemDropZone>()
33 Возвращает EItemDropZone::OntoItem
```

<a id="sym-846092"></a>

## FAvaSequenceItemDragDropOp::OnDropOnItem

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/DragDropOps/AvaSequenceItemDragDropOp.cpp, строка 36 · function

```
FReply FAvaSequenceItemDragDropOp::OnDropOnItem(FAvaSequenceItemPtr InTargetItem)
```

AST · строки 36–79

```
38 Если (!InTargetItem.IsValid() || !SequenceItem.IsValid())
40   Возвращает FReply::Unhandled()
43 Объявляет — UAvaSequence* const Sequence = SequenceItem->GetSequence();
44 Объявляет — UAvaSequence* const TargetSequence = InTargetItem->GetSequence();
46 Если (!Sequence || !TargetSequence || Sequence == TargetSequence)
48   Возвращает FReply::Unhandled()
51 Объявляет — FScopedTransaction Transaction(LOCTEXT("ReparentSequence", "Reparent Sequence"));
54 Если (TargetSequence == Sequence->GetParent())
56   Вызывает TargetSequence->RemoveChild(Sequence)
57   Если (UAvaSequence* const TargetParent = TargetSequence->GetParent())
59     Вызывает TargetParent->AddChild(Sequence)
61   Возвращает FReply::Handled()
65 Объявляет — UAvaSequence* CurrentItem = TargetSequence;
66 Цикл с условием — while (CurrentItem)
68   Если (CurrentItem->GetParent() == Sequence)
70     Вызывает Sequence->RemoveChild(CurrentItem)
71     Вызывает CurrentItem->SetParent(Sequence->GetParent())
72     Выходит из ближайшего цикла или switch — break;
74   Записывает в CurrentItem значение CurrentItem->GetParent()
77 Вызывает TargetSequence->AddChild(Sequence)
78 Возвращает FReply::Handled()
```

<a id="sym-846093"></a>

## FAvaSequenceItemDragDropOp::Init

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/DragDropOps/AvaSequenceItemDragDropOp.cpp, строка 81 · function

```
void FAvaSequenceItemDragDropOp::Init(const FAvaSequenceItemPtr & InSequenceItem,UActorFactory * InActorFactory)
```

AST · строки 81–93

```
83 Вызывает FAssetDragDropOp::Init({ InSequenceItem->GetSequence() }, TArray<FString>(), InActorFactory)
85 Записывает в SequenceItem значение InSequenceItem
86 Записывает в CurrentHoverText значение InSequenceItem->GetDisplayNameText()
87 Записывает в CurrentIconBrush значение InSequenceItem->GetIconBrush()
88 Записывает в CurrentIconColorAndOpacity значение FSlateColor::UseForeground()
89 Записывает в MouseCursor значение EMouseCursor::GrabHandClosed
91 Вызывает SetupDefaults()
92 Вызывает Construct()
```

<a id="sym-846094"></a>

## FAvaSequenceItemDragDropOp::GetDefaultDecorator

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/DragDropOps/AvaSequenceItemDragDropOp.cpp, строка 95 · function

```
TSharedPtr<SWidget> FAvaSequenceItemDragDropOp::GetDefaultDecorator() const
```

Возвращает результат FDecoratedDragDropOp::GetDefaultDecorator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–99

```
98 Возвращает FDecoratedDragDropOp::GetDefaultDecorator()
```

<a id="sym-846095"></a>

## FAvaSequenceItemDragDropOp::DRAG_DROP_OPERATOR_TYPE

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/DragDropOps/AvaSequenceItemDragDropOp.h, строка 16 · prototype

```
FAvaSequenceItemDragDropOp::DRAG_DROP_OPERATOR_TYPE(FAvaSequenceItemDragDropOp,FAssetDragDropOp)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-846096"></a>

## FAvaSequenceItemDragDropOp::OnCanDropItem

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/DragDropOps/AvaSequenceItemDragDropOp.h, строка 20 · prototype

```
TOptional<EItemDropZone> FAvaSequenceItemDragDropOp::OnCanDropItem(FAvaSequenceItemPtr InTargetItem) const
```

[Разбор связанной реализации](symbols-0847.md#sym-846091)

<a id="sym-846097"></a>

## FAvaSequenceItemDragDropOp::OnDropOnItem

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/DragDropOps/AvaSequenceItemDragDropOp.h, строка 22 · prototype

```
FReply FAvaSequenceItemDragDropOp::OnDropOnItem(FAvaSequenceItemPtr InTargetItem)
```

[Разбор связанной реализации](symbols-0847.md#sym-846092)

<a id="sym-846098"></a>

## FAvaSequenceItemDragDropOp::Init

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/DragDropOps/AvaSequenceItemDragDropOp.h, строка 25 · prototype

```
void FAvaSequenceItemDragDropOp::Init(const FAvaSequenceItemPtr & InSequenceItem,UActorFactory * InActorFactory)
```

[Разбор связанной реализации](symbols-0847.md#sym-846093)

<a id="sym-846099"></a>

## FAvaSequenceItemDragDropOp::InitThumbnail

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/DragDropOps/AvaSequenceItemDragDropOp.h, строка 28 · function

```
void FAvaSequenceItemDragDropOp::InitThumbnail()
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-846100"></a>

## FAvaSequenceItemDragDropOp::GetDefaultDecorator

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/DragDropOps/AvaSequenceItemDragDropOp.h, строка 32 · prototype

```
TSharedPtr<SWidget> FAvaSequenceItemDragDropOp::GetDefaultDecorator() const
```

[Разбор связанной реализации](symbols-0847.md#sym-846094)

Комментарий исходника

```
~ Begin FDecoratedDragDropOp
```

<a id="sym-846101"></a>

## IAvaSequenceItem::~IAvaSequenceItem

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/IAvaSequenceItem.h, строка 23 · prototype

```
IAvaSequenceItem::~IAvaSequenceItem()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-846102"></a>

## IAvaSequenceItem::GetSequence

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/IAvaSequenceItem.h, строка 25 · prototype

```
UAvaSequence * IAvaSequenceItem::GetSequence() const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-846103"></a>

## IAvaSequenceItem::GetDisplayNameText

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/IAvaSequenceItem.h, строка 27 · prototype

```
FText IAvaSequenceItem::GetDisplayNameText() const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-846104"></a>

## IAvaSequenceItem::GetIconBrush

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/IAvaSequenceItem.h, строка 29 · prototype

```
const FSlateBrush * IAvaSequenceItem::GetIconBrush() const
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-846105"></a>

## IAvaSequenceItem::GetLabel

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/IAvaSequenceItem.h, строка 31 · prototype

```
FName IAvaSequenceItem::GetLabel() const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-846106"></a>

## IAvaSequenceItem::CanRelabel

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/IAvaSequenceItem.h, строка 33 · prototype

```
bool IAvaSequenceItem::CanRelabel(const FText & InText,FText & OutErrorMessage) const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-846107"></a>

## IAvaSequenceItem::Relabel

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/IAvaSequenceItem.h, строка 35 · prototype

```
void IAvaSequenceItem::Relabel(const FName InLabel)
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-846108"></a>

## IAvaSequenceItem::RequestRelabel

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/IAvaSequenceItem.h, строка 37 · prototype

```
void IAvaSequenceItem::RequestRelabel()
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-846109"></a>

## IAvaSequenceItem::GetOnRelabel

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/IAvaSequenceItem.h, строка 39 · prototype

```
TAvaSequenceItemDelegate<FSimpleMulticastDelegate> & IAvaSequenceItem::GetOnRelabel()
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-846110"></a>

## IAvaSequenceItem::GetSequenceStatus

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/IAvaSequenceItem.h, строка 41 · prototype

```
bool IAvaSequenceItem::GetSequenceStatus(EMovieScenePlayerStatus::Type * OutStatus=nullptr,FFrameTime * OutCurrentFrame=nullptr,FFrameTime * OutTotalFrames=nullptr) const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-846111"></a>

## IAvaSequenceItem::RefreshChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/IAvaSequenceItem.h, строка 45 · prototype

```
void IAvaSequenceItem::RefreshChildren()
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-846112"></a>

## IAvaSequenceItem::GetChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/IAvaSequenceItem.h, строка 47 · prototype

```
const TArray<FAvaSequenceItemPtr> & IAvaSequenceItem::GetChildren() const
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-846113"></a>

## IAvaSequenceItem::OnCanAcceptDrop

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/IAvaSequenceItem.h, строка 49 · prototype

```
TOptional<EItemDropZone> IAvaSequenceItem::OnCanAcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone)
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-846114"></a>

## IAvaSequenceItem::OnAcceptDrop

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/IAvaSequenceItem.h, строка 51 · prototype

```
FReply IAvaSequenceItem::OnAcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone)
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-846115"></a>

## IAvaSequenceItem::OnDragDetected

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/IAvaSequenceItem.h, строка 53 · prototype

```
FReply IAvaSequenceItem::OnDragDetected(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-846116"></a>

## IAvaSequenceItem::Broadcast

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/IAvaSequenceItem.h, строка 57 · function

```
void IAvaSequenceItem::Broadcast(TAvaSequenceItemDelegate<T> & InDelegate)
```

Передаёт управление InDelegate.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 57–60

```
59 Вызывает InDelegate.Broadcast()
```

<a id="sym-846117"></a>

## SAvaSequenceItemRow::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/Widgets/SAvaSequenceItemRow.cpp, строка 10 · function

```
void SAvaSequenceItemRow::Construct(const FArguments & InArgs,const TSharedPtr<STableViewBase> & InOwnerTableView,const FAvaSequenceItemPtr & InItem,const TSharedPtr<FAvaSequencer> & InSequencer)
```

AST · строки 10–24

```
15 Записывает в ItemWeak значение InItem
16 Записывает в SequencerWeak значение InSequencer
18 Вызывает SMultiColumnTableRow::Construct(FSuperRowType::FArguments() .OnDragDetected(InItem.ToSharedRef(), &IAvaSequenceItem::OnDragDetected) .OnCanAcceptDrop(this, &SAvaSequenceItemRow::OnCanAcceptDrop) .OnAcceptDrop(this, &SAvaSequenceItemRow::OnAcceptDrop) .Padding(FMargin(0.f, 3.f)) , InOwnerTableView.ToSharedRef())
```

<a id="sym-846118"></a>

## SAvaSequenceItemRow::OnAcceptDrop

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/Widgets/SAvaSequenceItemRow.cpp, строка 26 · function

```
FReply SAvaSequenceItemRow::OnAcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone,FAvaSequenceItemPtr InItem)
```

AST · строки 26–34

```
29 Если (InItem.IsValid())
31   Возвращает InItem->OnAcceptDrop(InDragDropEvent, InDropZone)
33 Возвращает FReply::Unhandled()
```

<a id="sym-846119"></a>

## SAvaSequenceItemRow::OnCanAcceptDrop

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/Widgets/SAvaSequenceItemRow.cpp, строка 36 · function

```
TOptional<EItemDropZone> SAvaSequenceItemRow::OnCanAcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone,FAvaSequenceItemPtr InItem) const
```

AST · строки 36–44

```
39 Если (InItem.IsValid())
41   Возвращает InItem->OnCanAcceptDrop(InDragDropEvent, InDropZone)
43 Возвращает TOptional<EItemDropZone>()
```

<a id="sym-846120"></a>

## SAvaSequenceItemRow::GenerateWidgetForColumn

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/Widgets/SAvaSequenceItemRow.cpp, строка 46 · function

```
TSharedRef<SWidget> SAvaSequenceItemRow::GenerateWidgetForColumn(const FName & InColumnName)
```

AST · строки 46–56

```
48 Если (SequencerWeak.IsValid() && ItemWeak.IsValid())
50   Если (const TSharedPtr<IAvaSequenceColumn> Column = SequencerWeak.Pin()->FindSequenceColumn(InColumnName))
52     Возвращает Column->ConstructRowWidget(ItemWeak.Pin().ToSharedRef(), SharedThis(this))
55 Возвращает SNullWidget::NullWidget
```

<a id="sym-846121"></a>

## SAvaSequenceItemRow::OnMouseButtonDown

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/Widgets/SAvaSequenceItemRow.cpp, строка 58 · function

```
FReply SAvaSequenceItemRow::OnMouseButtonDown(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 58–74

```
60 Если (InMouseEvent.GetEffectingButton() == EKeys::LeftMouseButton && InMouseEvent.IsAltDown() && !InMouseEvent.IsShiftDown() && !InMouseEvent.IsControlDown())
65   Объявляет — TSharedRef<ITypedTableView<FAvaSequenceItemPtr>> OwnerTable = OwnerTablePtr.Pin().ToSharedRef();
67   Возвращает FReply::Handled() .DetectDrag(SharedThis(this), EKeys::LeftMouseButton) .SetUserFocus(OwnerTable->AsWidget(), EFocusCause::Mouse) .CaptureMouse(SharedThis(this))
73 Возвращает SMultiColumnTableRow::OnMouseButtonDown(InMyGeometry, InMouseEvent)
```

<a id="sym-846122"></a>

## SAvaSequenceItemRow::OnMouseButtonUp

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/Widgets/SAvaSequenceItemRow.cpp, строка 76 · function

```
FReply SAvaSequenceItemRow::OnMouseButtonUp(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 76–101

```
78 Если (InMouseEvent.GetEffectingButton() == EKeys::LeftMouseButton && InMouseEvent.IsAltDown() && !InMouseEvent.IsShiftDown() && !InMouseEvent.IsControlDown() && HasMouseCapture())
84   Объявляет — const bool bIsUnderMouse = InMyGeometry.IsUnderLocation(InMouseEvent.GetScreenSpacePosition());
85   Если (bIsUnderMouse && !bDragWasDetected)
87     Объявляет — TSharedRef<ITypedTableView<FAvaSequenceItemPtr>> OwnerTable = OwnerTablePtr.Pin().ToSharedRef();
89     Если (const TObjectPtrWrapTypeOf<FAvaSequenceItemPtr>* MyItemPtr = GetItemForThis(OwnerTable))
91       Вызывает OwnerTable->Private_ClearSelection()
92       Вызывает OwnerTable->Private_SetItemSelection(*MyItemPtr, true, true)
93       Вызывает OwnerTable->Private_SignalSelectionChanged(ESelectInfo::OnMouseClick)
95       Возвращает FReply::Handled().ReleaseMouseCapture()
100 Возвращает SMultiColumnTableRow::OnMouseButtonUp(InMyGeometry, InMouseEvent)
```

<a id="sym-846123"></a>

## SAvaSequenceItemRow::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/Widgets/SAvaSequenceItemRow.h, строка 19 · function

```
SAvaSequenceItemRow::SLATE_BEGIN_ARGS(SAvaSequenceItemRow)
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-846124"></a>

## SAvaSequenceItemRow::SLATE_END_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/Widgets/SAvaSequenceItemRow.h, строка 20 · prototype

```
SAvaSequenceItemRow::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-846125"></a>

## SAvaSequenceItemRow::OnAcceptDrop

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/Widgets/SAvaSequenceItemRow.h, строка 27 · prototype

```
FReply SAvaSequenceItemRow::OnAcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone,FAvaSequenceItemPtr InItem)
```

[Разбор связанной реализации](symbols-0847.md#sym-846118)

<a id="sym-846126"></a>

## SAvaSequenceItemRow::OnCanAcceptDrop

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/Widgets/SAvaSequenceItemRow.h, строка 31 · prototype

```
TOptional<EItemDropZone> SAvaSequenceItemRow::OnCanAcceptDrop(const FDragDropEvent & InDragDropEvent,EItemDropZone InDropZone,FAvaSequenceItemPtr InItem) const
```

[Разбор связанной реализации](symbols-0847.md#sym-846119)

<a id="sym-846127"></a>

## SAvaSequenceItemRow::GenerateWidgetForColumn

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/Widgets/SAvaSequenceItemRow.h, строка 36 · prototype

```
TSharedRef<SWidget> SAvaSequenceItemRow::GenerateWidgetForColumn(const FName & InColumnName)
```

[Разбор связанной реализации](symbols-0847.md#sym-846120)

Комментарий исходника

```
~ Begin SMultiColumnTableRow
```

<a id="sym-846128"></a>

## SAvaSequenceItemRow::OnMouseButtonDown

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/Widgets/SAvaSequenceItemRow.h, строка 41 · prototype

```
FReply SAvaSequenceItemRow::OnMouseButtonDown(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0847.md#sym-846121)

Комментарий исходника

```
~ Begin SWidget
```

<a id="sym-846129"></a>

## SAvaSequenceItemRow::OnMouseButtonUp

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/Widgets/SAvaSequenceItemRow.h, строка 42 · prototype

```
FReply SAvaSequenceItemRow::OnMouseButtonUp(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0847.md#sym-846122)

<a id="sym-846130"></a>

## UE::AvaSequencer::Private::GeneratePresetMenu

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/Widgets/SAvaSequenceTree.cpp, строка 28 · function

```
void UE::AvaSequencer::Private::GeneratePresetMenu(UToolMenu * InToolMenu)
```

AST · строки 28–88

```
30 Объявляет — const UAvaSequencerSettings* SequencerSettings = GetDefault<UAvaSequencerSettings>();
32 Объявляет — UAvaSequencerMenuContext* MenuContext = InToolMenu ? InToolMenu->FindContext<UAvaSequencerMenuContext>() : nullptr;
33 Если (!SequencerSettings || !MenuContext)
35   Завершает вызов без значения
38 Объявляет — TSharedPtr<FAvaSequencer> AvaSequencer = MenuContext->GetAvaSequencer();
39 Если (!AvaSequencer.IsValid())
41   Завершает вызов без значения
44 Объявляет — TSharedRef<FAvaSequencer> AvaSequencerRef = AvaSequencer.ToSharedRef();
47 Объявляет — TConstArrayView<FAvaSequencePreset> DefaultPresets = SequencerSettings->GetDefaultSequencePresets();
48 Если (!DefaultPresets.IsEmpty())
50   Объявляет — FToolMenuSection& DefaultPresetSection = InToolMenu->FindOrAddSection(TEXT("DefaultPresets"), LOCTEXT("DefaultPresetsLabel", "Default Presets"));
51   Перебор — for (const FAvaSequencePreset& Preset : DefaultPresets)
53     Вызывает DefaultPresetSection.AddMenuEntry(Preset.PresetName , FText::FromName(Preset.PresetName) , FText::FromName(Preset.PresetName) , FSlateIcon() , FToolUIActionChoice(FExecuteAction::CreateSP(AvaSequencerRef, &FAvaSequencer::ApplyDefaultPresetToSelection, Preset.PresetName)))
62 Объявляет — const TSet<FAvaSequencePreset>& CustomPresets = SequencerSettings->GetCustomSequencePresets();
63 Если (!CustomPresets.IsEmpty())
65   Объявляет — FToolMenuSection& CustomPresetSection = InToolMenu->FindOrAddSection(TEXT("CustomPresets"), LOCTEXT("CustomPresetsLabel", "Custom Presets"));
66   Перебор — for (const FAvaSequencePreset& Preset : CustomPresets)
68     Вызывает CustomPresetSection.AddMenuEntry(Preset.PresetName , FText::FromName(Preset.PresetName) , FText::FromName(Preset.PresetName) , FSlateIcon() , FToolUIActionChoice(FExecuteAction::CreateSP(AvaSequencerRef, &FAvaSequencer::ApplyCustomPresetToSelection, Preset.PresetName)))
77 Объявляет — FToolMenuSection& SettingsSection = InToolMenu->FindOrAddSection(TEXT("Settings"));
78 Вызывает SettingsSection.AddSeparator(NAME_None)
79 Вызывает SettingsSection.AddMenuEntry(TEXT("OpenSettings") , LOCTEXT("OpenSettingsLabel", "Open Settings") , LOCTEXT("OpenSettingsTooltip", "Opens the Settings to customize the sequence presets") , FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Settings") , FExecuteAction::CreateLambda([] { ISettingsModule& SettingsModule = FModuleManager::LoadModuleChecked<ISettingsModule>(TEXT("Settings")); SettingsModule.ShowViewer("Editor", UAvaSequencerSettings::SettingsCategory, UAvaSequencerSettings::SettingsSection); }))
```

<a id="sym-846131"></a>

## UE::AvaSequencer::Private::GeneratePresetMenu::__anonaba56f4f0102

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/Widgets/SAvaSequenceTree.cpp, строка 84 · function

```
UE::AvaSequencer::Private::GeneratePresetMenu::__anonaba56f4f0102
```

Лямбда AST · строки 84–87

```
83 Захват лямбды — []
85 Объявляет — ISettingsModule& SettingsModule = FModuleManager::LoadModuleChecked<ISettingsModule>(TEXT("Settings"));
86 Вызывает SettingsModule.ShowViewer("Editor", UAvaSequencerSettings::SettingsCategory, UAvaSequencerSettings::SettingsSection)
```

<a id="sym-846132"></a>

## SAvaSequenceTree::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/Widgets/SAvaSequenceTree.cpp, строка 91 · function

```
void SAvaSequenceTree::Construct(const FArguments & InArgs,const TSharedPtr<FAvaSequencer> & InSequencer,const TSharedPtr<SHeaderRow> & InHeaderRow)
```

AST · строки 91–148

```
95 Записывает в SequencerWeak значение InSequencer
96 Вызывает BindCommands(InSequencer.ToSharedRef())
98 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Padding(FMargin(2.0)) [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(2.f) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0.f) .VAlign(EVerticalAlignment::VAlign_Center) .AutoWidth() [ SNew(SPositiveActionButton) .OnGetMenuContent(this, &SAvaSequenceTree::CreateAddSequenceMenu) .Text(LOCTEXT("AddSequenceText", "Add")) ] + SHorizontalBox::Slot() .Padding(2.f, 0.f) .VAlign(VAlign_Center) [ SAssignNew(SearchBox, SSearchBox) .HintText(LOCTEXT("SearchSequencesText", "Search")) .OnTextChanged(this, &SAvaSequenceTree::OnSearchChanged) ] ] + SVerticalBox::Slot() .FillHeight(1.0f) [ SAssignNew(SequenceTreeView, STreeView<FAvaSequenceItemPtr>) .HeaderRow(InHeaderRow) .OnContextMenuOpening(this, &SAvaSequenceTree::OnContextMenuOpening) .OnGenerateRow(this, &SAvaSequenceTree::OnGenerateRow) .OnGetChildren(this, &SAvaSequenceTree::OnGetChildren) .OnSelectionChanged(this, &SAvaSequenceTree::OnSelectionChanged) .SelectionMode(ESelectionMode::Multi) .ClearSelectionOnClick(false) .TreeItemsSource(&InSequencer->GetRootSequenceItems()) ] + SVerticalBox::Slot() .AutoHeight() [ InSequencer->CreatePlayerToolBar(CommandList.ToSharedRef()) ] ] ]
```

<a id="sym-846133"></a>

## SAvaSequenceTree::OnContextMenuOpening

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/Widgets/SAvaSequenceTree.cpp, строка 150 · function

```
TSharedPtr<SWidget> SAvaSequenceTree::OnContextMenuOpening() const
```

AST · строки 150–188

```
152 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
153 Если (!ToolMenus)
155   Возвращает nullptr
158 Объявляет — constexpr const TCHAR* ContextMenuName = TEXT("AvaSequenceTreeContextMenu");
160 Если (!ToolMenus->IsMenuRegistered(ContextMenuName))
162   Объявляет — UToolMenu* const ToolMenu = ToolMenus->RegisterMenu(ContextMenuName, NAME_None, EMultiBoxType::Menu);
164   Объявляет — FToolMenuSection& Section = ToolMenu->FindOrAddSection(TEXT("SequenceActions"), LOCTEXT("SequenceActions", "Sequence Actions"));
166   Объявляет — const FAvaSequencerCommands& SequencerCommands = FAvaSequencerCommands::Get();
168   Объявляет — const FGenericCommands& GenericCommands = FGenericCommands::Get();
170   Вызывает Section.AddSubMenu(TEXT("ApplyPreset") , LOCTEXT("ApplyPresetLabel", "Apply Preset") , LOCTEXT("ApplyPresetTooltip", "Apply a Preset to the Selected Sequences") , FNewToolMenuDelegate::CreateStatic(&UE::AvaSequencer::Private::GeneratePresetMenu))
175   Вызывает Section.AddMenuEntry(SequencerCommands.SpawnSequencePlayer)
176   Вызывает Section.AddMenuEntry(SequencerCommands.ExportSequence)
177   Вызывает Section.AddMenuEntry(GenericCommands.Rename)
178   Вызывает Section.AddMenuEntry(GenericCommands.Duplicate)
179   Вызывает Section.AddSeparator(NAME_None)
180   Вызывает Section.AddMenuEntry(GenericCommands.Delete)
183 Объявляет — UAvaSequencerMenuContext* MenuContext = NewObject<UAvaSequencerMenuContext>();
184 Вызывает MenuContext->SetAvaSequencer(SequencerWeak)
186 Объявляет — FToolMenuContext ToolMenuContext(CommandList, nullptr, MenuContext);
187 Возвращает ToolMenus->GenerateWidget(ContextMenuName, ToolMenuContext)
```

<a id="sym-846134"></a>

## SAvaSequenceTree::BindCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/Widgets/SAvaSequenceTree.cpp, строка 190 · function

```
void SAvaSequenceTree::BindCommands(const TSharedRef<FAvaSequencer> & InSequencer)
```

AST · строки 190–233

```
192 Записывает в CommandList значение MakeShared<FUICommandList>()
194 Объявляет — const FGenericCommands& GenericCommands = FGenericCommands::Get();
196 Объявляет — const FAvaSequencerCommands& AvaSequencerCommands = FAvaSequencerCommands::Get();
198 Вызывает CommandList->MapAction(GenericCommands.Duplicate , FExecuteAction::CreateSP(InSequencer, &FAvaSequencer::DuplicateSequences_Execute) , FCanExecuteAction::CreateSP(InSequencer, &FAvaSequencer::DuplicateSequences_CanExecute))
202 Вызывает CommandList->MapAction(GenericCommands.Delete , FExecuteAction::CreateSP(InSequencer, &FAvaSequencer::DeleteSequences_Execute) , FCanExecuteAction::CreateSP(InSequencer, &FAvaSequencer::DeleteSequences_CanExecute))
206 Вызывает CommandList->MapAction(GenericCommands.Rename , FExecuteAction::CreateSP(InSequencer, &FAvaSequencer::RelabelSequence_Execute) , FCanExecuteAction::CreateSP(InSequencer, &FAvaSequencer::RelabelSequence_CanExecute))
210 Вызывает CommandList->MapAction(AvaSequencerCommands.PlaySelected , FExecuteAction::CreateSP(InSequencer, &FAvaSequencer::PlaySequences_Execute) , FCanExecuteAction::CreateSP(InSequencer, &FAvaSequencer::PlaySequences_CanExecute))
214 Вызывает CommandList->MapAction(AvaSequencerCommands.ContinueSelected , FExecuteAction::CreateSP(InSequencer, &FAvaSequencer::ContinueSequences_Execute) , FCanExecuteAction::CreateSP(InSequencer, &FAvaSequencer::ContinueSequences_CanExecute))
218 Вызывает CommandList->MapAction(AvaSequencerCommands.StopSelected , FExecuteAction::CreateSP(InSequencer, &FAvaSequencer::StopSequences_Execute) , FCanExecuteAction::CreateSP(InSequencer, &FAvaSequencer::StopSequences_CanExecute))
222 Вызывает CommandList->MapAction(AvaSequencerCommands.AddNew , FExecuteAction::CreateSP(InSequencer, &FAvaSequencer::AddSequence_Execute) , FCanExecuteAction::CreateSP(InSequencer, &FAvaSequencer::AddSequence_CanExecute))
226 Вызывает CommandList->MapAction(AvaSequencerCommands.ExportSequence , FExecuteAction::CreateSP(InSequencer, &FAvaSequencer::ExportSequences_Execute) , FCanExecuteAction::CreateSP(InSequencer, &FAvaSequencer::ExportSequences_CanExecute))
230 Вызывает CommandList->MapAction(AvaSequencerCommands.SpawnSequencePlayer , FExecuteAction::CreateSP(InSequencer, &FAvaSequencer::SpawnPlayers_Execute) , FCanExecuteAction::CreateSP(InSequencer, &FAvaSequencer::SpawnPlayers_CanExecute))
```

<a id="sym-846135"></a>

## SAvaSequenceTree::OnGenerateRow

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/Widgets/SAvaSequenceTree.cpp, строка 235 · function

```
TSharedRef<ITableRow> SAvaSequenceTree::OnGenerateRow(FAvaSequenceItemPtr InListItem,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST · строки 235–241

```
238 Объявляет — TSharedPtr<FAvaSequencer> Sequencer = SequencerWeak.Pin();
239 Вызывает check(Sequencer.IsValid())
240 Возвращает SNew(SAvaSequenceItemRow, InOwnerTableView, InListItem, Sequencer)
```

<a id="sym-846136"></a>

## SAvaSequenceTree::OnGetChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/Widgets/SAvaSequenceTree.cpp, строка 243 · function

```
void SAvaSequenceTree::OnGetChildren(FAvaSequenceItemPtr InItem,TArray<FAvaSequenceItemPtr> & OutChildren) const
```

AST · строки 243–249

```
245 Если (InItem)
247   Вызывает OutChildren.Append(InItem->GetChildren())
```

<a id="sym-846137"></a>

## SAvaSequenceTree::OnPostSetViewedSequence

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/Widgets/SAvaSequenceTree.cpp, строка 251 · function

```
void SAvaSequenceTree::OnPostSetViewedSequence(UAvaSequence * InSequence)
```

AST · строки 251–286

```
253 Если (bSyncingSelection || !SequencerWeak.IsValid())
255   Завершает вызов без значения
258 Если (InSequence == nullptr)
260   Вызывает SequenceTreeView->ClearSelection()
261   Завершает вызов без значения
264 Объявляет — TArray<FAvaSequenceItemPtr> RemainingItems = SequencerWeak.Pin()->GetRootSequenceItems();
265 Объявляет — FAvaSequenceItemPtr FoundItem;
267 Цикл с условием — while(!RemainingItems.IsEmpty())
269   Объявляет — const FAvaSequenceItemPtr Item = RemainingItems.Pop();
270   Если (!Item.IsValid())
272     Переходит к следующей итерации — continue;
274   Если (Item->GetSequence() == InSequence)
276     Записывает в FoundItem значение Item
277     Выходит из ближайшего цикла или switch — break;
279   Вызывает RemainingItems.Append(Item->GetChildren())
282 Если (FoundItem.IsValid())
284   Вызывает SequenceTreeView->SetSelection(FoundItem)
```

<a id="sym-846138"></a>

## SAvaSequenceTree::OnSelectionChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/Widgets/SAvaSequenceTree.cpp, строка 288 · function

```
void SAvaSequenceTree::OnSelectionChanged(FAvaSequenceItemPtr InSelectedItem,ESelectInfo::Type InSelectionInfo)
```

AST · строки 288–306

```
290 Если (bSyncingSelection)
292   Завершает вызов без значения
295 Объявляет — TSharedPtr<FAvaSequencer> Sequencer = SequencerWeak.Pin();
296 Если (!Sequencer.IsValid() || !InSelectedItem.IsValid())
298   Завершает вызов без значения
301 Если (UAvaSequence* const SelectedSequence = InSelectedItem->GetSequence())
303   Объявляет — TGuardValue<bool> Guard(bSyncingSelection, true);
304   Вызывает Sequencer->SetViewedSequence(SelectedSequence)
```

<a id="sym-846139"></a>

## SAvaSequenceTree::OnSearchChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/Widgets/SAvaSequenceTree.cpp, строка 308 · function

```
void SAvaSequenceTree::OnSearchChanged(const FText & InSearchText)
```

AST · строки 308–316

```
310 Если (SequencerWeak.IsValid())
312   Объявляет — FText ErrorMessage;
313   Вызывает SequencerWeak.Pin()->OnSequenceSearchChanged(InSearchText, ErrorMessage)
314   Вызывает SearchBox->SetError(ErrorMessage)
```

<a id="sym-846140"></a>

## SAvaSequenceTree::OnKeyDown

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/Widgets/SAvaSequenceTree.cpp, строка 318 · function

```
FReply SAvaSequenceTree::OnKeyDown(const FGeometry & InGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 318–325

```
320 Если (CommandList.IsValid() && CommandList->ProcessCommandBindings(InKeyEvent))
322   Возвращает FReply::Handled()
324 Возвращает FReply::Unhandled()
```

<a id="sym-846141"></a>

## SAvaSequenceTree::CreateAddSequencePresetMenu

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/Widgets/SAvaSequenceTree.cpp, строка 327 · function

```
void SAvaSequenceTree::CreateAddSequencePresetMenu(UToolMenu * InMenu)
```

AST · строки 327–378

```
329 Объявляет — const UAvaSequencerMenuContext* const MenuContext = InMenu->FindContext<UAvaSequencerMenuContext>();
330 Если (!MenuContext)
332   Завершает вызов без значения
335 Объявляет — const TSharedPtr<FAvaSequencer> AvaSequencer = MenuContext->GetAvaSequencer();
336 Если (!AvaSequencer.IsValid())
338   Завершает вызов без значения
341 Объявляет — const UAvaSequencerSettings* const SequencerSettings = GetDefault<UAvaSequencerSettings>();
342 Если (!SequencerSettings)
344   Завершает вызов без значения
347 Объявляет — auto AddGroup = [AvaSequenceRef = AvaSequencer.ToSharedRef()](FToolMenuSection& InSection, const FAvaSequencePresetGroup& InGroup) { FUIAction Action; Action.ExecuteAction.BindSP(AvaSequenceRef, &FAvaSequencer::AddSequencesFromPresetGroup, InGroup.GroupName); Action.CanExecuteAction.BindSP(AvaSequenceRef, &FAvaSequencer::CanAddSequence); InSection.AddMenuEntry(InGroup.GroupName , FText::FromName(InGroup.GroupName) , FText::FromName(InGroup.GroupName) , FSlateIcon() , FToolUIActionChoice(Action)); };
361 Объявляет — FToolMenuSection& TransitionLogicSection = InMenu->FindOrAddSection(TEXT("TransitionLogicGroups"));
362 Записывает в TransitionLogicSection.Label значение LOCTEXT("TransitionLogicGroupsLabel", "Transition Logic")
363 Перебор — for (const FAvaSequencePresetGroup& Group : SequencerSettings->GetTransitionLogicPresetGroups())
365   Вызывает AddGroup(TransitionLogicSection, Group)
369 Если (!SequencerSettings->GetCustomPresetGroups().IsEmpty())
371   Объявляет — FToolMenuSection& CustomSection = InMenu->FindOrAddSection(TEXT("CustomGroups"));
372   Записывает в CustomSection.Label значение LOCTEXT("CustomGroupsLabel", "Custom")
373   Перебор — for (const FAvaSequencePresetGroup& Group : SequencerSettings->GetCustomPresetGroups())
375     Вызывает AddGroup(CustomSection, Group)
```

<a id="sym-846142"></a>

## SAvaSequenceTree::CreateAddSequencePresetMenu::__anonaba56f4f0202

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/Widgets/SAvaSequenceTree.cpp, строка 348 · function

```
SAvaSequenceTree::CreateAddSequencePresetMenu::__anonaba56f4f0202(FToolMenuSection& InSection, const FAvaSequencePresetGroup& InGroup)
```

Лямбда AST · строки 348–358

```
347 Захват лямбды — [AvaSequenceRef = AvaSequencer.ToSharedRef()]
349 Объявляет — FUIAction Action;
350 Вызывает Action.ExecuteAction.BindSP(AvaSequenceRef, &FAvaSequencer::AddSequencesFromPresetGroup, InGroup.GroupName)
351 Вызывает Action.CanExecuteAction.BindSP(AvaSequenceRef, &FAvaSequencer::CanAddSequence)
353 Вызывает InSection.AddMenuEntry(InGroup.GroupName , FText::FromName(InGroup.GroupName) , FText::FromName(InGroup.GroupName) , FSlateIcon() , FToolUIActionChoice(Action))
```

<a id="sym-846143"></a>

## SAvaSequenceTree::CreateAddSequenceMenu

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/Widgets/SAvaSequenceTree.cpp, строка 380 · function

```
TSharedRef<SWidget> SAvaSequenceTree::CreateAddSequenceMenu() const
```

AST · строки 380–408

```
382 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
383 Если (!ToolMenus)
385   Возвращает SNullWidget::NullWidget
388 Объявляет — constexpr const TCHAR* ContextMenuName = TEXT("SAvaSequenceAddNewContextMenu");
390 Если (!ToolMenus->IsMenuRegistered(ContextMenuName))
392   Объявляет — UToolMenu* const ToolMenu = ToolMenus->RegisterMenu(ContextMenuName, NAME_None, EMultiBoxType::Menu);
394   Объявляет — FToolMenuSection& Section = ToolMenu->FindOrAddSection(NAME_None);
395   Вызывает Section.AddMenuEntry(FAvaSequencerCommands::Get().AddNew , LOCTEXT("AddSequenceLabel", "New sequence") , LOCTEXT("AddSequenceTooltip", "Adds a new Motion Design sequence.") , FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("Icons.Plus")))
400   Вызывает ToolMenu->AddDynamicSection(TEXT("SequencePresets"), FNewToolMenuDelegate::CreateStatic(&SAvaSequenceTree::CreateAddSequencePresetMenu))
403 Объявляет — UAvaSequencerMenuContext* MenuContext = NewObject<UAvaSequencerMenuContext>();
404 Вызывает MenuContext->SetAvaSequencer(SequencerWeak)
406 Объявляет — FToolMenuContext ToolMenuContext(CommandList, /*Extender*/nullptr, MenuContext);
407 Возвращает ToolMenus->GenerateWidget(ContextMenuName, ToolMenuContext)
```

<a id="sym-846144"></a>

## SAvaSequenceTree::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/Widgets/SAvaSequenceTree.h, строка 22 · function

```
SAvaSequenceTree::SLATE_BEGIN_ARGS(SAvaSequenceTree)
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-846145"></a>

## SAvaSequenceTree::SLATE_END_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/Widgets/SAvaSequenceTree.h, строка 23 · prototype

```
SAvaSequenceTree::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-846146"></a>

## SAvaSequenceTree::GetSequenceTreeView

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/Widgets/SAvaSequenceTree.h, строка 29 · function

```
TSharedPtr<STreeView<FAvaSequenceItemPtr>> SAvaSequenceTree::GetSequenceTreeView() const
```

AST · строки 29–29

```
29 Возвращает SequenceTreeView
```

<a id="sym-846147"></a>

## SAvaSequenceTree::OnContextMenuOpening

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/Widgets/SAvaSequenceTree.h, строка 31 · prototype

```
TSharedPtr<SWidget> SAvaSequenceTree::OnContextMenuOpening() const
```

[Разбор связанной реализации](symbols-0847.md#sym-846133)

<a id="sym-846148"></a>

## SAvaSequenceTree::BindCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/Widgets/SAvaSequenceTree.h, строка 33 · prototype

```
void SAvaSequenceTree::BindCommands(const TSharedRef<FAvaSequencer> & InSequencer)
```

[Разбор связанной реализации](symbols-0847.md#sym-846134)

<a id="sym-846149"></a>

## SAvaSequenceTree::OnGenerateRow

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/Widgets/SAvaSequenceTree.h, строка 35 · prototype

```
TSharedRef<ITableRow> SAvaSequenceTree::OnGenerateRow(FAvaSequenceItemPtr InItem,const TSharedRef<STableViewBase> & InOwnerTableView)
```

[Разбор связанной реализации](symbols-0847.md#sym-846135)

<a id="sym-846150"></a>

## SAvaSequenceTree::OnGetChildren

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/Widgets/SAvaSequenceTree.h, строка 37 · prototype

```
void SAvaSequenceTree::OnGetChildren(FAvaSequenceItemPtr InItem,TArray<FAvaSequenceItemPtr> & OutChildren) const
```

[Разбор связанной реализации](symbols-0847.md#sym-846136)

<a id="sym-846151"></a>

## SAvaSequenceTree::OnPostSetViewedSequence

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/Widgets/SAvaSequenceTree.h, строка 39 · prototype

```
void SAvaSequenceTree::OnPostSetViewedSequence(UAvaSequence * InSequence)
```

[Разбор связанной реализации](symbols-0847.md#sym-846137)

<a id="sym-846152"></a>

## SAvaSequenceTree::OnSelectionChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/Widgets/SAvaSequenceTree.h, строка 41 · prototype

```
void SAvaSequenceTree::OnSelectionChanged(FAvaSequenceItemPtr InSelectedItem,ESelectInfo::Type InSelectionInfo)
```

[Разбор связанной реализации](symbols-0847.md#sym-846138)

<a id="sym-846153"></a>

## SAvaSequenceTree::OnSearchChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/Widgets/SAvaSequenceTree.h, строка 43 · prototype

```
void SAvaSequenceTree::OnSearchChanged(const FText & InSearchText)
```

[Разбор связанной реализации](symbols-0847.md#sym-846139)

<a id="sym-846154"></a>

## SAvaSequenceTree::OnKeyDown

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/Widgets/SAvaSequenceTree.h, строка 46 · prototype

```
FReply SAvaSequenceTree::OnKeyDown(const FGeometry & InGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0847.md#sym-846140)

Комментарий исходника

```
~ Begin SWidget
```

<a id="sym-846155"></a>

## SAvaSequenceTree::CreateAddSequencePresetMenu

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/Widgets/SAvaSequenceTree.h, строка 51 · prototype

```
void SAvaSequenceTree::CreateAddSequencePresetMenu(UToolMenu * InMenu)
```

[Разбор связанной реализации](symbols-0847.md#sym-846141)

Комментарий исходника

```
Adds the preset options in the add sequence menu
```

<a id="sym-846156"></a>

## SAvaSequenceTree::CreateAddSequenceMenu

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/SequenceTree/Widgets/SAvaSequenceTree.h, строка 54 · prototype

```
TSharedRef<SWidget> SAvaSequenceTree::CreateAddSequenceMenu() const
```

[Разбор связанной реализации](symbols-0847.md#sym-846143)

Комментарий исходника

```
Creates the add sequence menu when the 'add' button gets clicked
```

<a id="sym-846157"></a>

## FAvaSequencePreset::ShouldModifySequence

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Settings/AvaSequencePreset.cpp, строка 6 · function

```
bool FAvaSequencePreset::ShouldModifySequence() const
```

AST · строки 6–9

```
8 Возвращает bEnableLabel || bEnableTag || bEnableMarks
```

<a id="sym-846158"></a>

## FAvaSequencePreset::ShouldModifyMovieScene

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Settings/AvaSequencePreset.cpp, строка 11 · function

```
bool FAvaSequencePreset::ShouldModifyMovieScene() const
```

AST · строки 11–14

```
13 Возвращает bEnableMarks
```

<a id="sym-846159"></a>

## FAvaSequencePreset::ApplyPreset

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Settings/AvaSequencePreset.cpp, строка 16 · function

```
void FAvaSequencePreset::ApplyPreset(UAvaSequence * InSequence) const
```

AST · строки 16–84

```
19 Если (!InSequence)
21   Завершает вызов без значения
24 Если (ShouldModifySequence())
26   Вызывает InSequence->Modify()
29 Если (bEnableLabel && !SequenceLabel.IsNone())
31   Вызывает InSequence->SetLabel(SequenceLabel)
34 Если (bEnableTag)
36   Вызывает InSequence->SetSequenceTag(SequenceTag.MakeTagHandle())
40 Объявляет — UMovieScene* MovieScene = InSequence->GetMovieScene();
41 Если (!MovieScene)
43   Завершает вызов без значения
46 Если (ShouldModifyMovieScene())
48   Вызывает MovieScene->Modify()
51 Объявляет — const FFrameRate TickResolution = MovieScene->GetTickResolution();
53 Если (bEnableEndTime)
55   Объявляет — const FFrameTime EndFrame = EndTime * TickResolution;
57   Объявляет — const FFrameNumber StartFrame = FMath::Min(FFrameNumber(0), EndFrame.FrameNumber);
58   Вызывает MovieScene->SetPlaybackRange(TRange<FFrameNumber>(StartFrame, EndFrame.FrameNumber+1))
61 Если (bEnableMarks)
63   Вызывает MovieScene->DeleteMarkedFrames()
65   Объявляет — const FFrameRate DisplayRate = MovieScene->GetDisplayRate();
67   Перебор — for (const FAvaMarkSetting& MarkSetting : Marks)
69     Объявляет — FMovieSceneMarkedFrame MarkedFrame;
71     Записывает в MarkedFrame.Label значение MarkSetting.Label
72     Записывает в MarkedFrame.FrameNumber значение FFrameRate::TransformTime(FFrameTime(MarkSetting.FrameNumber), DisplayRate, TickResolution).FloorToFrame()
74     Вызывает MovieScene->AddMarkedFrame(MarkedFrame)
77   Вызывает InSequence->UpdateMarkList()
79   Перебор — for (const FAvaMarkSetting& MarkSetting : Marks)
81     Вызывает InSequence->FindOrAddMark(MarkSetting.Label).CopyFromMark(MarkSetting.Mark)
```

<a id="sym-846160"></a>

## UE::AvaSequencer::Private::CreateDefaultPreset

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Settings/AvaSequencerSettings.cpp, строка 9 · function

```
FAvaSequencePreset UE::AvaSequencer::Private::CreateDefaultPreset(FName InSequenceType)
```

AST · строки 9–18

```
11 Объявляет — FAvaSequencePreset Preset;
12 Записывает в Preset.PresetName значение InSequenceType
13 Записывает в Preset.bEnableLabel значение true
14 Записывает в Preset.SequenceLabel значение InSequenceType
15 Записывает в Preset.bEnableEndTime значение true
16 Записывает в Preset.EndTime значение 1.0
17 Возвращает Preset
```

<a id="sym-846161"></a>

## UE::AvaSequencer::Private::CreateDefaultPreset

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Settings/AvaSequencerSettings.cpp, строка 20 · function

```
FAvaSequencePreset UE::AvaSequencer::Private::CreateDefaultPreset(FName InSequenceType,const FAvaTagSoftHandle & InSequenceTag)
```

AST · строки 20–26

```
22 Объявляет — FAvaSequencePreset Preset = CreateDefaultPreset(InSequenceType);
23 Записывает в Preset.bEnableTag значение true
24 Записывает в Preset.SequenceTag значение InSequenceTag
25 Возвращает Preset
```

<a id="sym-846162"></a>

## UE::AvaSequencer::Private::MakeDefaultSequencePresets

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Settings/AvaSequencerSettings.cpp, строка 28 · function

```
TArray<FAvaSequencePreset> UE::AvaSequencer::Private::MakeDefaultSequencePresets()
```

AST · строки 28–40

```
30 Объявляет — const FAvaSequenceDefaultTags& DefaultTags = FAvaSequenceDefaultTags::Get();
33 Возвращает { CreateDefaultPreset(TEXT("In"), DefaultTags.In), CreateDefaultPreset(TEXT("Out"), DefaultTags.Out), CreateDefaultPreset(UAvaSequencerSettings::DefaultChangeInName), CreateDefaultPreset(UAvaSequencerSettings::DefaultChangeOutName), }
```

<a id="sym-846163"></a>

## UE::AvaSequencer::Private::MakeTransitionLogicPresetGroups

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Settings/AvaSequencerSettings.cpp, строка 42 · function

```
TArray<FAvaSequencePresetGroup> UE::AvaSequencer::Private::MakeTransitionLogicPresetGroups()
```

AST · строки 42–68

```
44 Объявляет — TArray<FAvaSequencePresetGroup> PresetGroups;
48 Объявляет — FAvaSequencePresetGroup& PresetGroup = PresetGroups.AddDefaulted_GetRef();
49 Записывает в PresetGroup.GroupName значение UAvaSequencerSettings::TransitionLogicStarterGroup
51 Вызывает PresetGroup.PresetNames.SetNum(4)
52 Записывает в PresetGroup.PresetNames[0] значение TEXT("In")
53 Записывает в PresetGroup.PresetNames[1] значение TEXT("Out")
54 Записывает в PresetGroup.PresetNames[2] значение UAvaSequencerSettings::DefaultChangeInName
55 Записывает в PresetGroup.PresetNames[3] значение UAvaSequencerSettings::DefaultChangeOutName
60 Объявляет — FAvaSequencePresetGroup& PresetGroup = PresetGroups.AddDefaulted_GetRef();
61 Записывает в PresetGroup.GroupName значение UAvaSequencerSettings::TransitionLogicSubLayerGroup
63 Вызывает PresetGroup.PresetNames.SetNum(2)
64 Записывает в PresetGroup.PresetNames[0] значение UAvaSequencerSettings::DefaultChangeInName
65 Записывает в PresetGroup.PresetNames[1] значение UAvaSequencerSettings::DefaultChangeOutName
67 Возвращает PresetGroups
```

<a id="sym-846164"></a>

## UAvaSequencerSettings::UAvaSequencerSettings

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Settings/AvaSequencerSettings.cpp, строка 76 · function

```
UAvaSequencerSettings::UAvaSequencerSettings()
```

AST · строки 76–82

```
78 Записывает в CategoryName значение SettingsCategory
79 Записывает в SectionName значение SettingsSection
81 Записывает в DisplayRate.FrameRate значение FFrameRate(60000, 1001)
```

<a id="sym-846165"></a>

## UAvaSequencerSettings::FindPreset

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Settings/AvaSequencerSettings.cpp, строка 84 · function

```
const FAvaSequencePreset * UAvaSequencerSettings::FindPreset(FName InPresetName) const
```

AST · строки 84–99

```
86 Объявляет — const FAvaSequencePreset::FKeyType Key(InPresetName);
88 Если (const FAvaSequencePreset* FoundPreset = CustomSequencePresets.FindByHash(GetTypeHash(Key), Key))
90   Возвращает FoundPreset
93 Если (const FAvaSequencePreset* FoundPreset = GetDefaultSequencePresets().FindByKey(Key))
95   Возвращает FoundPreset
98 Возвращает nullptr
```

<a id="sym-846166"></a>

## UAvaSequencerSettings::FindPresetGroup

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Settings/AvaSequencerSettings.cpp, строка 101 · function

```
const FAvaSequencePresetGroup * UAvaSequencerSettings::FindPresetGroup(FName InGroupName) const
```

AST · строки 101–116

```
103 Объявляет — const FAvaSequencePresetGroup::FKeyType Key(InGroupName);
105 Если (const FAvaSequencePresetGroup* FoundGroup = CustomPresetGroups.FindByHash(GetTypeHash(Key), Key))
107   Возвращает FoundGroup
110 Если (const FAvaSequencePresetGroup* FoundGroup = GetTransitionLogicPresetGroups().FindByKey(Key))
112   Возвращает FoundGroup
115 Возвращает nullptr
```

<a id="sym-846167"></a>

## UAvaSequencerSettings::GatherPresetsFromGroup

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Settings/AvaSequencerSettings.cpp, строка 118 · function

```
TArray<const FAvaSequencePreset * > UAvaSequencerSettings::GatherPresetsFromGroup(FName InGroupName) const
```

AST · строки 118–137

```
120 Объявляет — const FAvaSequencePresetGroup* PresetGroup = FindPresetGroup(InGroupName);
121 Если (!PresetGroup)
123   Возвращает {}
126 Объявляет — TArray<const FAvaSequencePreset*> Presets;
127 Вызывает Presets.Reserve(PresetGroup->PresetNames.Num())
129 Перебор — for (const FName PresetName : PresetGroup->PresetNames)
131   Если (const FAvaSequencePreset* Preset = FindPreset(PresetName))
133     Вызывает Presets.Add(Preset)
136 Возвращает Presets
```

<a id="sym-846168"></a>

## UAvaSequencerSettings::GetDefaultSequencePresets

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Settings/AvaSequencerSettings.cpp, строка 139 · function

```
TConstArrayView<FAvaSequencePreset> UAvaSequencerSettings::GetDefaultSequencePresets() const
```

AST · строки 139–143

```
141 Объявляет — static const TArray<FAvaSequencePreset> DefaultPresets = UE::AvaSequencer::Private::MakeDefaultSequencePresets();
142 Возвращает DefaultPresets
```

<a id="sym-846169"></a>

## UAvaSequencerSettings::GetTransitionLogicPresetGroups

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/Settings/AvaSequencerSettings.cpp, строка 145 · function

```
TConstArrayView<FAvaSequencePresetGroup> UAvaSequencerSettings::GetTransitionLogicPresetGroups() const
```

AST · строки 145–149

```
147 Объявляет — static const TArray<FAvaSequencePresetGroup> TransitionLogicGroups = UE::AvaSequencer::Private::MakeTransitionLogicPresetGroups();
148 Возвращает TransitionLogicGroups
```

<a id="sym-846170"></a>

## FAvaStaggerBarElement::FromTrack

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/AvaStaggerBarElement.cpp, строка 9 · function

```
FAvaStaggerBarElement FAvaStaggerBarElement::FromTrack(const TViewModelPtr<ITrackAreaExtension> & InTrackAreaExtension)
```

AST · строки 9–26

```
11 Перебор — for (const FViewModelPtr& TrackAreaModel : InTrackAreaExtension->GetTopLevelChildTrackAreaModels())
13   Если (const TViewModelPtr<FLayerBarModel> BarModel = TrackAreaModel.ImplicitCast())
15     Возвращает BarModel
18 Перебор — for (const TViewModelPtr<ILayerBarExtension>& TrackAreaModel : InTrackAreaExtension->GetTrackAreaModelListAs<ILayerBarExtension>())
20   Если (const TViewModelPtr<ILayerBarExtension> BarModel = TrackAreaModel.ImplicitCast())
22     Возвращает BarModel
25 Возвращает FAvaStaggerBarElement()
```

<a id="sym-846171"></a>

## FAvaStaggerBarElement::FAvaStaggerBarElement

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/AvaStaggerBarElement.cpp, строка 28 · function

```
FAvaStaggerBarElement::FAvaStaggerBarElement(const TViewModelPtr<FLayerBarModel> & InBarModel)
```

AST · строки 28–37

```
30 Если (const TViewModelPtr<IOutlinerExtension> LinkedOutlinerItem = InBarModel->GetLinkedOutlinerItem())
32   Вызывает BarModel.Emplace<TViewModelPtr<FLayerBarModel>>(InBarModel)
33   Записывает в OutlinerItem значение LinkedOutlinerItem
34   Записывает в Range значение InBarModel->ComputeRange()
35   Записывает в OriginalFrame значение Range.GetLowerBoundValue()
```

<a id="sym-846172"></a>

## FAvaStaggerBarElement::FAvaStaggerBarElement

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/AvaStaggerBarElement.cpp, строка 39 · function

```
FAvaStaggerBarElement::FAvaStaggerBarElement(const TViewModelPtr<ILayerBarExtension> & InBarModel)
```

AST · строки 39–48

```
41 Если (const TViewModelPtr<FLinkedOutlinerExtension> LinkedOutlinerExtension = InBarModel.ImplicitCast())
43   Вызывает BarModel.Emplace<TViewModelPtr<ILayerBarExtension>>(InBarModel)
44   Записывает в OutlinerItem значение LinkedOutlinerExtension->GetLinkedOutlinerItem()
45   Записывает в Range значение InBarModel->GetLayerBarRange()
46   Записывает в OriginalFrame значение Range.GetLowerBoundValue()
```

<a id="sym-846173"></a>

## FAvaStaggerBarElement::IsValid

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/AvaStaggerBarElement.cpp, строка 50 · function

```
bool FAvaStaggerBarElement::IsValid() const
```

AST · строки 50–61

```
52 Если (const TViewModelPtr<FLayerBarModel>* LayerBarModel = BarModel.TryGet<TViewModelPtr<FLayerBarModel>>())
54   Возвращает LayerBarModel->IsValid()
56 Если (const TViewModelPtr<ILayerBarExtension>* LayerBarExtension = BarModel.TryGet<TViewModelPtr<ILayerBarExtension>>())
58   Возвращает LayerBarExtension->IsValid()
60 Возвращает false
```

<a id="sym-846174"></a>

## FAvaStaggerBarElement::Offset

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/AvaStaggerBarElement.cpp, строка 63 · function

```
void FAvaStaggerBarElement::Offset(const FFrameNumber InDelta)
```

AST · строки 63–73

```
65 Если (const TViewModelPtr<FLayerBarModel>* LayerBarModel = BarModel.TryGet<TViewModelPtr<FLayerBarModel>>())
67   Вызывает (*LayerBarModel)->Offset(InDelta)
69 Иначе
69   Если (const TViewModelPtr<ILayerBarExtension>* LayerBarExtension = BarModel.TryGet<TViewModelPtr<ILayerBarExtension>>())
71     Вызывает (*LayerBarExtension)->OffsetLayerBar(InDelta)
```

<a id="sym-846175"></a>

## FAvaStaggerBarElement::FromTrack

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/AvaStaggerBarElement.h, строка 22 · prototype

```
FAvaStaggerBarElement FAvaStaggerBarElement::FromTrack(const UE::Sequencer::TViewModelPtr<UE::Sequencer::ITrackAreaExtension> & InTrackAreaExtension)
```

Реализация для этой записи пока не установлена.

<a id="sym-846176"></a>

## FAvaStaggerBarElement::FAvaStaggerBarElement

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/AvaStaggerBarElement.h, строка 24 · function

```
FAvaStaggerBarElement::FAvaStaggerBarElement()
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-846177"></a>

## FAvaStaggerBarElement::FAvaStaggerBarElement

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/AvaStaggerBarElement.h, строка 25 · prototype

```
FAvaStaggerBarElement::FAvaStaggerBarElement(const UE::Sequencer::TViewModelPtr<UE::Sequencer::FLayerBarModel> & InLayerBar)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 25](symbols-0847.md#sym-846170)

<a id="sym-846178"></a>

## FAvaStaggerBarElement::FAvaStaggerBarElement

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/AvaStaggerBarElement.h, строка 26 · prototype

```
FAvaStaggerBarElement::FAvaStaggerBarElement(const UE::Sequencer::TViewModelPtr<UE::Sequencer::ILayerBarExtension> & InSection)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 25](symbols-0847.md#sym-846170)

<a id="sym-846179"></a>

## FAvaStaggerBarElement::operator ==

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/AvaStaggerBarElement.h, строка 28 · function

```
bool FAvaStaggerBarElement::operator ==(const FAvaStaggerBarElement & InOther)
```

AST · строки 28–43

```
30 Если (BarModel.IsType<UE::Sequencer::TViewModelPtr<UE::Sequencer::FLayerBarModel>>())
32   Возвращает InOther.BarModel.IsType<UE::Sequencer::TViewModelPtr<UE::Sequencer::FLayerBarModel>>() && InOther.BarModel.Get<UE::Sequencer::TViewModelPtr<UE::Sequencer::FLayerBarModel>>() == BarModel.Get<UE::Sequencer::TViewModelPtr<UE::Sequencer::FLayerBarModel>>()
36 Если (BarModel.IsType<UE::Sequencer::TViewModelPtr<UE::Sequencer::ILayerBarExtension>>())
38   Возвращает InOther.BarModel.IsType<UE::Sequencer::TViewModelPtr<UE::Sequencer::ILayerBarExtension>>() && InOther.BarModel.Get<UE::Sequencer::TViewModelPtr<UE::Sequencer::ILayerBarExtension>>() == BarModel.Get<UE::Sequencer::TViewModelPtr<UE::Sequencer::ILayerBarExtension>>()
42 Возвращает false
```

<a id="sym-846180"></a>

## FAvaStaggerBarElement::IsValid

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/AvaStaggerBarElement.h, строка 45 · prototype

```
bool FAvaStaggerBarElement::IsValid() const
```

[Разбор связанной реализации](symbols-0847.md#sym-846173)

<a id="sym-846181"></a>

## FAvaStaggerBarElement::Offset

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/AvaStaggerBarElement.h, строка 47 · prototype

```
void FAvaStaggerBarElement::Offset(const FFrameNumber InDelta)
```

[Разбор связанной реализации](symbols-0847.md#sym-846174)

<a id="sym-846182"></a>

## FAvaStaggerTool::FAvaStaggerKeyElement::FAvaStaggerKeyElement

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/AvaStaggerTool.cpp, строка 25 · function

```
FAvaStaggerTool::FAvaStaggerKeyElement::FAvaStaggerKeyElement(TViewModelPtr<FChannelModel> InKeyChannelModel,FKeyHandle InKeyHandle,FFrameNumber InOriginalFrame)
```

Границы Ctags · строки 25–31

```
30 Пустое тело функции.
```

<a id="sym-846183"></a>

## FAvaStaggerTool::FAvaStaggerTool

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/AvaStaggerTool.cpp, строка 33 · function

```
FAvaStaggerTool::FAvaStaggerTool(FAvaSequencer & InOwner)
```

AST · строки 33–39

```
34 Инициализирует — : FAvaSequencerAction(InOwner)
36 Вызывает Settings.Reset(NewObject<UAvaSequencerStaggerSettings>(GetTransientPackage(), NAME_None, RF_Transient | RF_Transactional))
38 Вызывает OnResetToDefaults()
```

<a id="sym-846184"></a>

## FAvaStaggerTool::~FAvaStaggerTool

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/AvaStaggerTool.cpp, строка 41 · function

```
FAvaStaggerTool::~FAvaStaggerTool()
```

Передаёт управление CloseToolWindow без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 41–44

```
43 Вызывает CloseToolWindow()
```

<a id="sym-846185"></a>

## FAvaStaggerTool::GetSettings

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/AvaStaggerTool.cpp, строка 46 · function

```
TObjectPtr<UAvaSequencerStaggerSettings> FAvaStaggerTool::GetSettings() const
```

Возвращает результат Settings.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–49

```
48 Возвращает Settings.Get()
```

<a id="sym-846186"></a>

## FAvaStaggerTool::MapAction

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/AvaStaggerTool.cpp, строка 51 · function

```
void FAvaStaggerTool::MapAction(const TSharedRef<FUICommandList> & InCommandList)
```

AST · строки 51–56

```
53 Вызывает InCommandList->MapAction(FAvaSequencerCommands::Get().OpenStaggerTool , FExecuteAction::CreateSP(this, &FAvaStaggerTool::Execute) , FCanExecuteAction::CreateSP(this, &FAvaStaggerTool::CanExecute))
```

<a id="sym-846187"></a>

## FAvaStaggerTool::OnSequencerClosed

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/AvaStaggerTool.cpp, строка 58 · function

```
void FAvaStaggerTool::OnSequencerClosed()
```

Передаёт управление CloseToolWindow без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 58–61

```
60 Вызывает CloseToolWindow()
```

<a id="sym-846188"></a>

## FAvaStaggerTool::CanExecute

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/AvaStaggerTool.cpp, строка 63 · function

```
bool FAvaStaggerTool::CanExecute() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 63–66

```
65 Возвращает true
```

<a id="sym-846189"></a>

## FAvaStaggerTool::Execute

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/AvaStaggerTool.cpp, строка 68 · function

```
void FAvaStaggerTool::Execute()
```

AST · строки 68–111

```
70 Если (ToolWindow.IsValid())
72   Вызывает ToolWindow->BringToFront()
73   Завершает вызов без значения
76 Вызывает CacheOriginalElements()
78 Записывает в ToolWindow значение SNew(SWindow) .Title(LOCTEXT("StaggerToolDialogTitle", "Stagger Tool")) .SizingRule(ESizingRule::Autosized) .SupportsMaximize(false) .SupportsMinimize(false) .Content() [ SAssignNew(ToolWidget, SAvaStaggerTool, SharedThis(this)) .OnResetToDefaults(this, &FAvaStaggerTool::OnResetToDefaults) .OnSettingChange(this, &FAvaStaggerTool::OnSettingChange) .OnApply(this, &FAvaStaggerTool::OnApply) ]
92 Вызывает ToolWindow->SetOnWindowClosed(FOnWindowClosed::CreateLambda([this](const TSharedRef<SWindow>&) { ToolWindow.Reset(); ToolWindow = nullptr; }))
98 Объявляет — const TSharedPtr<ISequencer> Sequencer = Owner.GetSequencerPtr();
100 Объявляет — const TSharedPtr<SWindow> ParentWindow = Sequencer.IsValid() ? FSlateApplication::Get().FindBestParentWindowForDialogs(Sequencer->GetSequencerWidget()) : nullptr;
101 Если (ParentWindow.IsValid())
103   Вызывает FSlateApplication::Get().AddWindowAsNativeChild(ToolWindow.ToSharedRef(), ParentWindow.ToSharedRef())
105 Иначе
107   Вызывает FSlateApplication::Get().AddWindow(ToolWindow.ToSharedRef())
110 Вызывает BindToSequencerSelectionChange()
```

<a id="sym-846190"></a>

## FAvaStaggerTool::Execute::__anon3119d83a0102

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/AvaStaggerTool.cpp, строка 93 · function

```
FAvaStaggerTool::Execute::__anon3119d83a0102(const TSharedRef<SWindow>&)
```

Лямбда AST · строки 93–96

```
92 Захват лямбды — [this]
94 Вызывает ToolWindow.Reset()
95 Записывает в ToolWindow значение nullptr
```

<a id="sym-846191"></a>

## FAvaStaggerTool::BindToSequencerSelectionChange

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/AvaStaggerTool.cpp, строка 113 · function

```
void FAvaStaggerTool::BindToSequencerSelectionChange()
```

AST · строки 113–128

```
115 Объявляет — TSharedPtr<ISequencer> Sequencer = Owner.GetSequencerPtr();
116 Если (!Sequencer.IsValid())
118   Завершает вызов без значения
121 Если (const TSharedPtr<FSequencerEditorViewModel> ViewModel = Sequencer->GetViewModel())
123   Если (const TSharedPtr<FSequencerSelection> Selection = ViewModel->GetSelection())
125     Вызывает Selection->OnChanged.AddSP(this, &FAvaStaggerTool::OnSequencerSelectionChanged)
```

<a id="sym-846192"></a>

## FAvaStaggerTool::UnbindToSequencerSelectionChange

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/AvaStaggerTool.cpp, строка 130 · function

```
void FAvaStaggerTool::UnbindToSequencerSelectionChange()
```

AST · строки 130–145

```
132 Объявляет — TSharedPtr<ISequencer> Sequencer = Owner.GetSequencerPtr();
133 Если (!Sequencer.IsValid())
135   Завершает вызов без значения
138 Если (const TSharedPtr<FSequencerEditorViewModel> ViewModel = Sequencer->GetViewModel())
140   Если (const TSharedPtr<FSequencerSelection> Selection = ViewModel->GetSelection())
142     Вызывает Selection->OnChanged.RemoveAll(this)
```

<a id="sym-846193"></a>

## FAvaStaggerTool::OnResetToDefaults

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/AvaStaggerTool.cpp, строка 147 · function

```
void FAvaStaggerTool::OnResetToDefaults()
```

Передаёт управление Settings->ResetToolOptions без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 147–150

```
149 Вызывает Settings->ResetToolOptions()
```

<a id="sym-846194"></a>

## FAvaStaggerTool::OnSettingChange

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/AvaStaggerTool.cpp, строка 152 · function

```
void FAvaStaggerTool::OnSettingChange(const FName InPropertyName)
```

AST · строки 152–164

```
154 Если (InPropertyName == GET_MEMBER_NAME_CHECKED(UAvaSequencerStaggerSettings, bAutoApply) && !Settings->bAutoApply)
157   Завершает вызов без значения
160 Если (Settings->bAutoApply)
162   Вызывает OnApply()
```

<a id="sym-846195"></a>

## FAvaStaggerTool::OnApply

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/AvaStaggerTool.cpp, строка 166 · function

```
void FAvaStaggerTool::OnApply()
```

Передаёт управление Stagger без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 166–169

```
168 Вызывает Stagger()
```

<a id="sym-846196"></a>

## FAvaStaggerTool::OnSequencerSelectionChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/AvaStaggerTool.cpp, строка 171 · function

```
void FAvaStaggerTool::OnSequencerSelectionChanged()
```

AST · строки 171–184

```
173 Вызывает CacheOriginalElements()
175 Если (!HasValidSelection())
178   Записывает в Settings->bAutoApply значение false
180 Иначе
180   Если (Settings->bAutoApply)
182     Вызывает OnApply()
```

<a id="sym-846197"></a>

## FAvaStaggerTool::CloseToolWindow

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/AvaStaggerTool.cpp, строка 186 · function

```
void FAvaStaggerTool::CloseToolWindow()
```

AST · строки 186–194

```
188 Если (ToolWindow.IsValid())
190   Вызывает ToolWindow->RequestDestroyWindow()
191   Вызывает ToolWindow.Reset()
192   Записывает в ToolWindow значение nullptr
```

<a id="sym-846198"></a>

## FAvaStaggerTool::HasValidSelection

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/AvaStaggerTool.cpp, строка 196 · function

```
bool FAvaStaggerTool::HasValidSelection() const
```

AST · строки 196–199

```
198 Возвращает IsBarSelection() || IsKeySelection()
```

<a id="sym-846199"></a>

## FAvaStaggerTool::IsBarSelection

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/AvaStaggerTool.cpp, строка 201 · function

```
bool FAvaStaggerTool::IsBarSelection() const
```

AST · строки 201–204

```
203 Возвращает OriginalBarElements.Num() > 1 && OriginalKeyElements.Num() == 0
```

<a id="sym-846200"></a>

## FAvaStaggerTool::IsKeySelection

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/AvaStaggerTool.cpp, строка 206 · function

```
bool FAvaStaggerTool::IsKeySelection() const
```

AST · строки 206–209

```
208 Возвращает OriginalKeyElements.Num() > 1 && OriginalBarElements.Num() == 0
```

<a id="sym-846201"></a>

## FAvaStaggerTool::GetSelectionCount

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/AvaStaggerTool.cpp, строка 211 · function

```
int32 FAvaStaggerTool::GetSelectionCount() const
```

AST · строки 211–224

```
213 Если (IsBarSelection())
215   Возвращает OriginalBarElements.Num()
218 Если (IsKeySelection())
220   Возвращает OriginalKeyElements.Num()
223 Возвращает 0
```

<a id="sym-846202"></a>

## FAvaStaggerTool::ConvertTime

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/AvaStaggerTool.cpp, строка 226 · function

```
FFrameNumber FAvaStaggerTool::ConvertTime(FFrameTime InSourceTime) const
```

AST · строки 226–232

```
228 Объявляет — TSharedRef<ISequencer> Sequencer = Owner.GetOrCreateSequencer();
229 Объявляет — const FFrameRate FocusedDisplayRate = Sequencer->GetFocusedDisplayRate();
230 Объявляет — const FFrameRate FocusedTickResolution = Sequencer->GetFocusedTickResolution();
231 Возвращает ConvertFrameTime(InSourceTime, FocusedDisplayRate, FocusedTickResolution).RoundToFrame()
```

<a id="sym-846203"></a>

## FAvaStaggerTool::GetOperationRange

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/AvaStaggerTool.cpp, строка 234 · function

```
TRange<FFrameNumber> FAvaStaggerTool::GetOperationRange(const EAvaSequencerStaggerRange InRange) const
```

AST · строки 234–251

```
236 Объявляет — TSharedRef<ISequencer> Sequencer = Owner.GetOrCreateSequencer();
238 Выбор ветви — switch (InRange)
240   Ветка default
241   Ветка EAvaSequencerStaggerRange::Playback
242     Возвращает Sequencer->GetPlaybackRange()
244   Ветка EAvaSequencerStaggerRange::Selection
245     Возвращает Sequencer->GetSelectionRange()
247   Ветка EAvaSequencerStaggerRange::Custom
248     Объявляет — const FFrameNumber MaxRange = ConvertTime(Settings->ToolOptions.CustomRange);
249     Возвращает TRange<FFrameNumber>(0, MaxRange)
```

<a id="sym-846204"></a>

## FAvaStaggerTool::GetInterval

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/AvaStaggerTool.cpp, строка 253 · function

```
FFrameNumber FAvaStaggerTool::GetInterval(const FFrameNumber InRangeSize,const int32 InElementCount,const FFrameNumber InElementSize) const
```

AST · строки 253–270

```
255 Выбор ветви — switch (Settings->ToolOptions.Distribution)
257   Ветка default
258   Ветка EAvaSequencerStaggerDistribution::Increment
260     Возвращает Settings->ToolOptions.bUseCurve && InElementSize.Value != 0 ? InElementSize : CachedInterval
263   Ветка EAvaSequencerStaggerDistribution::Range
264     Возвращает InRangeSize.Value / InElementCount
266   Ветка EAvaSequencerStaggerDistribution::Random
267     Объявляет — const int32 AdjustedMax = FMath::Clamp(InRangeSize.Value - InElementSize.Value, 0, InRangeSize.Value);
268     Возвращает RandomStream.RandRange(0, AdjustedMax)
```

<a id="sym-846205"></a>

## FAvaStaggerTool::CalculateBarElementFrameSpan

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/AvaStaggerTool.cpp, строка 272 · function

```
FFrameNumber FAvaStaggerTool::CalculateBarElementFrameSpan(const TArray<FAvaStaggerBarElement> & InElements,const int32 InStopIndex)
```

AST · строки 272–284

```
274 Объявляет — FFrameNumber OutFrame;
275 Цикл — for (int32 Index = 0; Index < InElements.Num(); ++Index)
277   Если (Index == InStopIndex)
279     Выходит из ближайшего цикла или switch — break;
281   Обновляет OutFrame операцией += с InElements[Index].Range.Size<FFrameNumber>()
283 Возвращает MoveTemp(OutFrame)
```

<a id="sym-846206"></a>

## FAvaStaggerTool::GetBarElementOperationOffset

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/AvaStaggerTool.cpp, строка 286 · function

```
FFrameNumber FAvaStaggerTool::GetBarElementOperationOffset(const FAvaStaggerBarElement & InElement) const
```

AST · строки 286–291

```
288 Объявляет — const FFrameNumber RangeSize = InElement.Range.Size<FFrameNumber>();
289 Объявляет — const float Position = Settings->ToolOptions.OperationPoint * RangeSize.Value;
290 Возвращает FMath::FloorToInt32(Position)
```

<a id="sym-846207"></a>

## FAvaStaggerTool::CacheOriginalElements

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/AvaStaggerTool.cpp, строка 293 · function

```
void FAvaStaggerTool::CacheOriginalElements()
```

AST · строки 293–320

```
295 Объявляет — const TSharedPtr<FSequencerSelection> SequencerSelection = GetSequencerSelection();
296 Если (!SequencerSelection.IsValid())
298   Завершает вызов без значения
301 Объявляет — const int32 OutlinerCount = SequencerSelection->Outliner.Num();
302 Объявляет — const int32 TrackAreaCount = SequencerSelection->TrackArea.Num();
303 Объявляет — const int32 KeyFrameCount = SequencerSelection->KeySelection.Num();
305 Вызывает OriginalBarElements.Empty()
306 Вызывает OriginalKeyElements.Empty()
308 Если ((OutlinerCount > 1 && TrackAreaCount == 0 && KeyFrameCount == 0) || (OutlinerCount <= 1 && TrackAreaCount > 1 && KeyFrameCount == 0))
311   Записывает в OriginalBarElements значение GatherSelectionBarElements(SequencerSelection)
313 Иначе
313   Если (OutlinerCount == 0 && TrackAreaCount == 0 && KeyFrameCount > 1)
315     Записывает в OriginalKeyElements значение GatherSelectionKeyElements()
318 Записывает в CachedBarCount значение OriginalBarElements.Num()
319 Записывает в CachedKeyCount значение OriginalKeyElements.Num()
```

<a id="sym-846208"></a>

## FAvaStaggerTool::FindFirstBarStaggerPoint

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/AvaStaggerTool.cpp, строка 322 · function

```
FFrameNumber FAvaStaggerTool::FindFirstBarStaggerPoint() const
```

AST · строки 322–356

```
324 Объявляет — FFrameNumber OutFrameNumber;
326 Выбор ветви — switch (Settings->ToolOptions.Distribution)
328   Ветка EAvaSequencerStaggerDistribution::Increment
329     Выходит из ближайшего цикла или switch — break;
331   Ветка EAvaSequencerStaggerDistribution::Range
332     Выбор ветви — switch (Settings->ToolOptions.Range)
334       Ветка EAvaSequencerStaggerRange::Playback
335         Записывает в OutFrameNumber значение Owner.GetOrCreateSequencer()->GetPlaybackRange().GetLowerBoundValue()
336         Обновляет OutFrameNumber операцией += с CachedShiftFrames
337         Возвращает MoveTemp(OutFrameNumber)
339       Ветка EAvaSequencerStaggerRange::Selection
340         Записывает в OutFrameNumber значение Owner.GetOrCreateSequencer()->GetSelectionRange().GetLowerBoundValue()
341         Обновляет OutFrameNumber операцией += с CachedShiftFrames
342         Возвращает MoveTemp(OutFrameNumber)
344       Ветка EAvaSequencerStaggerRange::Custom
345         Выходит из ближайшего цикла или switch — break;
347     Выходит из ближайшего цикла или switch — break;
349   Ветка EAvaSequencerStaggerDistribution::Random
350     Объявляет — const FFrameNumber ElementSize = OriginalBarElements[0].Range.Size<FFrameNumber>();
351     Объявляет — const FFrameNumber Interval = GetInterval(CachedRangeSize, CachedBarCount, ElementSize);
352     Возвращает CachedRange.GetLowerBoundValue() + Interval + CachedShiftFrames
355 Возвращает GetStartPosition(OriginalBarElements)
```

<a id="sym-846209"></a>

## FAvaStaggerTool::FindFirstKeyStaggerPoint

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/AvaStaggerTool.cpp, строка 358 · function

```
FFrameNumber FAvaStaggerTool::FindFirstKeyStaggerPoint() const
```

AST · строки 358–367

```
360 Если (Settings->ToolOptions.Distribution == EAvaSequencerStaggerDistribution::Random)
362   Объявляет — const FFrameNumber Interval = GetInterval(CachedRangeSize, CachedKeyCount);
363   Возвращает CachedRange.GetLowerBoundValue() + Interval + CachedShiftFrames
366 Возвращает GetStartPosition(OriginalBarElements)
```

<a id="sym-846210"></a>

## FAvaStaggerTool::GatherSelectionBarElements

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/AvaStaggerTool.cpp, строка 369 · function

```
TArray<FAvaStaggerBarElement> FAvaStaggerTool::GatherSelectionBarElements(const TSharedPtr<FSequencerSelection> & InSequencerSelection) const
```

AST · строки 369–435

```
371 Если (!InSequencerSelection.IsValid())
373   Возвращает {}
376 Объявляет — TArray<FAvaStaggerBarElement> OutBarElements;
378 Объявляет — const int32 OutlinerCount = InSequencerSelection->Outliner.Num();
379 Объявляет — const int32 TrackAreaCount = InSequencerSelection->TrackArea.Num();
381 Если (OutlinerCount > 1)
383   Вызывает OutBarElements.Reserve(OutlinerCount)
385   Перебор — for (const FViewModelPtr& ViewModel : InSequencerSelection->Outliner)
387     Объявляет — const TViewModelPtr<ITrackAreaExtension> TrackArea = ViewModel.ImplicitCast();
388     Если (!TrackArea.IsValid())
390       Переходит к следующей итерации — continue;
393     Объявляет — FAvaStaggerBarElement NewElement = FAvaStaggerBarElement::FromTrack(TrackArea);
394     Если (NewElement.IsValid())
396       Вызывает OutBarElements.Add(NewElement)
400 Иначе
400   Если (OutlinerCount <= 1 && TrackAreaCount > 0)
402     Вызывает OutBarElements.Reserve(TrackAreaCount)
404     Перебор — for (const FViewModelPtr& ViewModel : InSequencerSelection->TrackArea)
406       Если (const TViewModelPtr<FLayerBarModel> LayerBarModel = ViewModel.ImplicitCast())
408         Вызывает OutBarElements.Add(LayerBarModel)
410       Иначе
410         Если (const TViewModelPtr<ILayerBarExtension> LayerBarExtension = ViewModel.ImplicitCast())
412           Вызывает OutBarElements.Add(LayerBarExtension)
418 Перебор — for (const FAvaStaggerBarElement& BarElement : OutBarElements)
420   Если (!BarElement.OutlinerItem.IsValid())
422     Переходит к следующей итерации — continue;
425   Перебор — for (const TViewModelPtr<IOutlinerExtension>& ChildOutlinerExtension : BarElement.OutlinerItem.AsModel()->GetDescendantsOfType<IOutlinerExtension>())
427     Если (InSequencerSelection->Outliner.IsSelected(ChildOutlinerExtension))
429       Возвращает {}
434 Возвращает OutBarElements
```

<a id="sym-846211"></a>

## FAvaStaggerTool::GatherSelectionKeyElements

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/AvaStaggerTool.cpp, строка 437 · function

```
TArray<FAvaStaggerTool::FAvaStaggerKeyElement> FAvaStaggerTool::GatherSelectionKeyElements() const
```

AST · строки 437–469

```
439 Объявляет — const TSharedPtr<FSequencerSelection> SequencerSelection = GetSequencerSelection();
440 Если (!SequencerSelection.IsValid())
442   Возвращает {}
445 Объявляет — TArray<FAvaStaggerKeyElement> OutElements;
448 Вызывает OutElements.Reserve(SequencerSelection->KeySelection.Num())
450 Перебор — for (const FKeyHandle KeyHandle : SequencerSelection->KeySelection)
452   Если (KeyHandle != FKeyHandle::Invalid())
454     Если (const TViewModelPtr<FChannelModel> KeyModel = SequencerSelection->KeySelection.GetModelForKey(KeyHandle))
456       Объявляет — const UMovieSceneSection* const KeySection = KeyModel->GetSection();
457       Если (KeySection && !KeySection->IsReadOnly())
459         Объявляет — FFrameNumber KeyFrameNumber;
460         Вызывает KeyModel->GetChannel()->GetKeyTime(KeyHandle, KeyFrameNumber)
462         Вызывает OutElements.Add(FAvaStaggerKeyElement(KeyModel, KeyHandle, KeyFrameNumber))
468 Возвращает MoveTemp(OutElements)
```

<a id="sym-846212"></a>

## FAvaStaggerTool::CalculateLocalCurveOffset

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/AvaStaggerTool.cpp, строка 471 · function

```
FFrameNumber FAvaStaggerTool::CalculateLocalCurveOffset(const float InCurveTime,const TRange<FFrameNumber> & InRange) const
```

AST · строки 471–516

```
473 Объявляет — const FRichCurve* const RichCurve = Settings->ToolOptions.Curve.GetRichCurve();
474 Если (!RichCurve)
476   Возвращает FFrameNumber()
479 Объявляет — float MinTime = 0.f;
480 Объявляет — float MaxTime = 0.f;
481 Вызывает RichCurve->GetTimeRange(MinTime, MaxTime)
483 Объявляет — float MinValue = 0.f;
484 Объявляет — float MaxValue = 0.f;
485 Вызывает RichCurve->GetValueRange(MinValue, MaxValue)
487 Объявляет — const FFrameNumber RangeSize = InRange.Size<FFrameNumber>();
489 Объявляет — float AdjustedCurveTime = InCurveTime + Settings->ToolOptions.CurveOffset;
490 Если (AdjustedCurveTime > 1.f)
492   Обновляет AdjustedCurveTime операцией -= с 1.f
494 Иначе
494   Если (AdjustedCurveTime < -1.f)
496     Обновляет AdjustedCurveTime операцией += с 1.f
503 Объявляет — const float LocalMappedCurveTime = UKismetMathLibrary::MapRangeClamped(AdjustedCurveTime , 0.f, 1.f , MinTime, MaxTime);
507 Объявляет — const float EvalValue = RichCurve->Eval(LocalMappedCurveTime);
511 Объявляет — const float LocalFrameOffset = UKismetMathLibrary::MapRangeClamped(EvalValue , MinValue, MaxValue , 0.f, RangeSize.Value);
515 Возвращает FMath::RoundToInt32(LocalFrameOffset)
```

<a id="sym-846213"></a>

## FAvaStaggerTool::FindNextStaggerLocation

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/AvaStaggerTool.cpp, строка 518 · function

```
FFrameNumber FAvaStaggerTool::FindNextStaggerLocation(const FAvaStaggerBarElement & InElement,const int32 InElementIndex,const FFrameNumber InFirstFrame,const FFrameNumber InCurrentFrame) const
```

AST · строки 518–565

```
523 Объявляет — const FRichCurve* const RichCurve = Settings->ToolOptions.Curve.GetRichCurve();
524 Объявляет — const FFrameNumber ElementSize = InElement.Range.Size<FFrameNumber>();
525 Объявляет — const FFrameNumber Interval = GetInterval(CachedRangeSize, CachedBarCount, ElementSize);
527 Если (Settings->ToolOptions.bUseCurve)
529   Если (!RichCurve)
531     Возвращает InFirstFrame
534   Объявляет — const FFrameNumber FullFrameSpan = CalculateBarElementFrameSpan(OriginalBarElements);
535   Объявляет — const FFrameNumber ElementFrameSpan = CalculateBarElementFrameSpan(OriginalBarElements, InElementIndex + 1);
536   Объявляет — const float ElementStartPercentOfRange = static_cast<float>(ElementFrameSpan.Value) / static_cast<float>(FullFrameSpan.Value);
538   Если (Settings->ToolOptions.Distribution == EAvaSequencerStaggerDistribution::Increment)
540     Объявляет — const FFrameNumber LocalCurveOffset = CalculateLocalCurveOffset(ElementStartPercentOfRange, TRange<FFrameNumber>(0, FullFrameSpan));
541     Возвращает InFirstFrame + LocalCurveOffset + Interval
544   Объявляет — const float CurveStepTime = 1.f / CachedBarCount;
545   Объявляет — const float CurveTime = CurveStepTime * InElementIndex;
547   Объявляет — const FFrameNumber LocalCurveOffset = CalculateLocalCurveOffset(CurveTime, CachedRange);
548   Возвращает InFirstFrame + LocalCurveOffset + Interval
551 Если (Settings->ToolOptions.Distribution == EAvaSequencerStaggerDistribution::Random)
553   Если (OriginalBarElements.IsValidIndex(InElementIndex + 1))
555     Объявляет — const FAvaStaggerBarElement& NextElement = OriginalBarElements[InElementIndex + 1];
556     Объявляет — const FFrameNumber NextElementSize = NextElement.Range.Size<FFrameNumber>();
557     Объявляет — const FFrameNumber RandomInterval = GetInterval(CachedRangeSize, CachedBarCount, NextElementSize);
558     Возвращает CachedRange.GetLowerBoundValue() + RandomInterval + CachedShiftFrames
560   Возвращает CachedRange.GetLowerBoundValue() + CachedShiftFrames
563 Объявляет — const FFrameNumber OperationOffset = GetBarElementOperationOffset(InElement);
564 Возвращает InCurrentFrame + OperationOffset + Interval
```

<a id="sym-846214"></a>

## FAvaStaggerTool::FindNextStaggerLocation

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/AvaStaggerTool.cpp, строка 567 · function

```
FFrameNumber FAvaStaggerTool::FindNextStaggerLocation(const FAvaStaggerKeyElement & InElement,const int32 InElementIndex,const FFrameNumber InFirstFrame,const FFrameNumber InCurrentFrame) const
```

AST · строки 567–594

```
572 Объявляет — const FRichCurve* const RichCurve = Settings->ToolOptions.Curve.GetRichCurve();
573 Объявляет — const FFrameNumber Interval = GetInterval(CachedRangeSize, CachedKeyCount);
575 Если (Settings->ToolOptions.bUseCurve)
577   Если (!RichCurve)
579     Возвращает InFirstFrame
582   Объявляет — const float CurveStepTime = 1.f / CachedKeyCount;
583   Объявляет — const FFrameNumber NextStaggerFrameNumber = CalculateLocalCurveOffset(CurveStepTime * InElementIndex, CachedRange);
585   Возвращает InFirstFrame + NextStaggerFrameNumber + Interval
588 Если (Settings->ToolOptions.Distribution == EAvaSequencerStaggerDistribution::Random)
590   Возвращает CachedRange.GetLowerBoundValue() + CachedShiftFrames
593 Возвращает InCurrentFrame + Interval
```

<a id="sym-846215"></a>

## FAvaStaggerTool::Stagger

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/AvaStaggerTool.cpp, строка 596 · function

```
void FAvaStaggerTool::Stagger()
```

AST · строки 596–629

```
598 Записывает в CachedRange значение GetOperationRange(Settings->ToolOptions.Range)
599 Записывает в CachedRangeSize значение CachedRange.Size<FFrameNumber>()
600 Записывает в CachedInterval значение ConvertTime(Settings->ToolOptions.Interval)
601 Записывает в CachedShiftFrames значение ConvertTime(Settings->ToolOptions.Shift)
603 Если (Settings->ToolOptions.Distribution == EAvaSequencerStaggerDistribution::Random)
605   Записывает в RandomStream значение FRandomStream(Settings->ToolOptions.RandomSeed)
608 Если (IsBarSelection())
611   Перебор — for (FAvaStaggerBarElement& Element : OriginalBarElements)
613     Вызывает Element.Offset(-Element.LastOffset)
614     Записывает в Element.LastOffset значение 0
617   Вызывает StaggerBarElements()
619 Иначе
619   Если (IsKeySelection())
622     Перебор — for (FAvaStaggerKeyElement& Element : OriginalKeyElements)
624       Вызывает SetKeyElementTime(Element, Element.OriginalFrame)
627     Вызывает StaggerKeyElements()
```

<a id="sym-846216"></a>

## FAvaStaggerTool::IsAutoApplying

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/AvaStaggerTool.cpp, строка 631 · function

```
bool FAvaStaggerTool::IsAutoApplying() const
```

AST · строки 631–634

```
633 Возвращает Settings->bAutoApply
```

<a id="sym-846217"></a>

## FAvaStaggerTool::StaggerBarElements

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/AvaStaggerTool.cpp, строка 636 · function

```
void FAvaStaggerTool::StaggerBarElements()
```

AST · строки 636–668

```
638 Если (CachedBarCount <= 1)
640   Завершает вызов без значения
643 Объявляет — FScopedTransaction Transaction(LOCTEXT("StaggerLayers", "Stagger Layers"));
645 Объявляет — const FFrameNumber FirstStaggerPoint = FindFirstBarStaggerPoint();
647 Объявляет — FFrameNumber NextStaggerPoint = FirstStaggerPoint;
648 Объявляет — int32 CurrentElementNum = 0;
649 Объявляет — int32 CurrentGroupNum = 0;
651 Перебор — for (FAvaStaggerBarElement& Element : OriginalBarElements)
653   Записывает в Element.LastOffset значение NextStaggerPoint - Element.OriginalFrame
654   Вызывает Element.Offset(Element.LastOffset)
656   Операция — ++CurrentGroupNum
659   Если (CurrentGroupNum == Settings->ToolOptions.Grouping)
661     Записывает в NextStaggerPoint значение FindNextStaggerLocation(Element, CurrentElementNum, FirstStaggerPoint, NextStaggerPoint)
663     Записывает в CurrentGroupNum значение 0
666   Операция — ++CurrentElementNum
```

<a id="sym-846218"></a>

## FAvaStaggerTool::StaggerKeyElements

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/AvaStaggerTool.cpp, строка 670 · function

```
void FAvaStaggerTool::StaggerKeyElements()
```

AST · строки 670–701

```
672 Если (CachedKeyCount <= 1)
674   Завершает вызов без значения
678 Объявляет — FScopedTransaction Transaction(LOCTEXT("StaggerKeyFrames", "Stagger Key Frames"));
680 Объявляет — const FFrameNumber FirstStaggerPoint = FindFirstKeyStaggerPoint();
682 Объявляет — FFrameNumber NextStaggerPoint = FirstStaggerPoint;
683 Объявляет — int32 CurrentElementNum = 0;
684 Объявляет — int32 CurrentGroupNum = 0;
686 Перебор — for (FAvaStaggerKeyElement& Element : OriginalKeyElements)
688   Вызывает SetKeyElementTime(Element, NextStaggerPoint)
690   Операция — ++CurrentElementNum
691   Операция — ++CurrentGroupNum
694   Если (CurrentGroupNum == Settings->ToolOptions.Grouping)
696     Записывает в NextStaggerPoint значение FindNextStaggerLocation(Element, CurrentElementNum, FirstStaggerPoint, NextStaggerPoint)
698     Записывает в CurrentGroupNum значение 0
```

<a id="sym-846219"></a>

## FAvaStaggerTool::CanAlignToPlayhead

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/AvaStaggerTool.cpp, строка 703 · function

```
bool FAvaStaggerTool::CanAlignToPlayhead() const
```

AST · строки 703–707

```
705 Объявляет — TSharedPtr<ISequencer> Sequencer = Owner.GetSequencerPtr();
706 Возвращает Sequencer.IsValid() ? FSequencerSelectionAlignmentUtils::CanAlignSelection(*Sequencer) : false
```

<a id="sym-846220"></a>

## FAvaStaggerTool::AlignToPlayhead

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/AvaStaggerTool.cpp, строка 709 · function

```
void FAvaStaggerTool::AlignToPlayhead()
```

AST · строки 709–715

```
711 Если (TSharedPtr<ISequencer> Sequencer = Owner.GetSequencerPtr())
713   Вызывает FSequencerSelectionAlignmentUtils::AlignSelectionToPlayhead(*Sequencer)
```

<a id="sym-846221"></a>

## FAvaStaggerTool::SetKeyElementTime

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/AvaStaggerTool.cpp, строка 717 · function

```
void FAvaStaggerTool::SetKeyElementTime(const FAvaStaggerKeyElement & InElement,const FFrameNumber InKeyTime)
```

AST · строки 717–735

```
719 Если (!InElement.KeyChannelModel.IsValid())
721   Завершает вызов без значения
724 Объявляет — UMovieSceneSection* const Section = InElement.KeyChannelModel->GetSection();
725 Если (!IsValid(Section) || !Section->IsReadOnly())
727   Завершает вызов без значения
730 Если (Section->TryModify())
732   Вызывает InElement.KeyChannelModel->GetKeyArea()->SetKeyTime(InElement.KeyHandle, InKeyTime)
733   Вызывает Section->ExpandToFrame(InElement.OriginalFrame)
```

<a id="sym-846222"></a>

## FAvaStaggerTool::FAvaStaggerTool

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/AvaStaggerTool.h, строка 29 · prototype

```
FAvaStaggerTool::FAvaStaggerTool(FAvaSequencer & InOwner)
```

[Разбор связанной реализации](symbols-0847.md#sym-846183)

<a id="sym-846223"></a>

## FAvaStaggerTool::GetSettings

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/AvaStaggerTool.h, строка 32 · prototype

```
TObjectPtr<UAvaSequencerStaggerSettings> FAvaStaggerTool::GetSettings() const
```

[Разбор связанной реализации](symbols-0847.md#sym-846185)

<a id="sym-846224"></a>

## FAvaStaggerTool::HasValidSelection

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/AvaStaggerTool.h, строка 34 · prototype

```
bool FAvaStaggerTool::HasValidSelection() const
```

[Разбор связанной реализации](symbols-0847.md#sym-846198)

<a id="sym-846225"></a>

## FAvaStaggerTool::IsBarSelection

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/AvaStaggerTool.h, строка 36 · prototype

```
bool FAvaStaggerTool::IsBarSelection() const
```

[Разбор связанной реализации](symbols-0847.md#sym-846199)

<a id="sym-846226"></a>

## FAvaStaggerTool::IsKeySelection

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/AvaStaggerTool.h, строка 37 · prototype

```
bool FAvaStaggerTool::IsKeySelection() const
```

[Разбор связанной реализации](symbols-0847.md#sym-846200)

<a id="sym-846227"></a>

## FAvaStaggerTool::GetSelectionCount

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/AvaStaggerTool.h, строка 39 · prototype

```
int32 FAvaStaggerTool::GetSelectionCount() const
```

[Разбор связанной реализации](symbols-0847.md#sym-846201)

<a id="sym-846228"></a>

## FAvaStaggerTool::Stagger

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/AvaStaggerTool.h, строка 41 · prototype

```
void FAvaStaggerTool::Stagger()
```

[Разбор связанной реализации](symbols-0847.md#sym-846215)

<a id="sym-846229"></a>

## FAvaStaggerTool::IsAutoApplying

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/AvaStaggerTool.h, строка 43 · prototype

```
bool FAvaStaggerTool::IsAutoApplying() const
```

[Разбор связанной реализации](symbols-0847.md#sym-846216)

<a id="sym-846230"></a>

## FAvaStaggerTool::OnSequencerSelectionChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/AvaStaggerTool.h, строка 45 · prototype

```
void FAvaStaggerTool::OnSequencerSelectionChanged()
```

[Разбор связанной реализации](symbols-0847.md#sym-846196)

<a id="sym-846231"></a>

## FAvaStaggerTool::CanAlignToPlayhead

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/AvaStaggerTool.h, строка 47 · prototype

```
bool FAvaStaggerTool::CanAlignToPlayhead() const
```

[Разбор связанной реализации](symbols-0847.md#sym-846219)

<a id="sym-846232"></a>

## FAvaStaggerTool::AlignToPlayhead

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/AvaStaggerTool.h, строка 48 · prototype

```
void FAvaStaggerTool::AlignToPlayhead()
```

[Разбор связанной реализации](symbols-0847.md#sym-846220)

<a id="sym-846233"></a>

## FAvaStaggerTool::CloseToolWindow

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/AvaStaggerTool.h, строка 50 · prototype

```
void FAvaStaggerTool::CloseToolWindow()
```

[Разбор связанной реализации](symbols-0847.md#sym-846197)

<a id="sym-846234"></a>

## FAvaStaggerTool::FAvaStaggerKeyElement::FAvaStaggerKeyElement

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/AvaStaggerTool.h, строка 55 · prototype

```
FAvaStaggerTool::FAvaStaggerKeyElement::FAvaStaggerKeyElement(UE::Sequencer::TViewModelPtr<UE::Sequencer::FChannelModel> InKeyChannelModel,FKeyHandle InKeyHandle,FFrameNumber InOriginalFrame=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-846235"></a>

## FAvaStaggerTool::MapAction

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/AvaStaggerTool.h, строка 64 · prototype

```
void FAvaStaggerTool::MapAction(const TSharedRef<FUICommandList> & InCommandList)
```

[Разбор связанной реализации](symbols-0847.md#sym-846186)

Комментарий исходника

```
~ Begin FAvaSequencerAction
```

<a id="sym-846236"></a>

## FAvaStaggerTool::OnSequencerClosed

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/AvaStaggerTool.h, строка 65 · prototype

```
void FAvaStaggerTool::OnSequencerClosed()
```

[Разбор связанной реализации](symbols-0847.md#sym-846187)

<a id="sym-846237"></a>

## FAvaStaggerTool::CanExecute

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/AvaStaggerTool.h, строка 68 · prototype

```
bool FAvaStaggerTool::CanExecute() const
```

[Разбор связанной реализации](symbols-0847.md#sym-846188)

<a id="sym-846238"></a>

## FAvaStaggerTool::Execute

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/AvaStaggerTool.h, строка 69 · prototype

```
void FAvaStaggerTool::Execute()
```

[Разбор связанной реализации](symbols-0847.md#sym-846189)

<a id="sym-846239"></a>

## FAvaStaggerTool::BindToSequencerSelectionChange

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/AvaStaggerTool.h, строка 71 · prototype

```
void FAvaStaggerTool::BindToSequencerSelectionChange()
```

[Разбор связанной реализации](symbols-0847.md#sym-846191)

<a id="sym-846240"></a>

## FAvaStaggerTool::UnbindToSequencerSelectionChange

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/AvaStaggerTool.h, строка 72 · prototype

```
void FAvaStaggerTool::UnbindToSequencerSelectionChange()
```

[Разбор связанной реализации](symbols-0847.md#sym-846192)

<a id="sym-846241"></a>

## FAvaStaggerTool::OnResetToDefaults

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/AvaStaggerTool.h, строка 74 · prototype

```
void FAvaStaggerTool::OnResetToDefaults()
```

[Разбор связанной реализации](symbols-0847.md#sym-846193)

<a id="sym-846242"></a>

## FAvaStaggerTool::OnSettingChange

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/AvaStaggerTool.h, строка 75 · prototype

```
void FAvaStaggerTool::OnSettingChange(const FName InPropertyName)
```

[Разбор связанной реализации](symbols-0847.md#sym-846194)

<a id="sym-846243"></a>

## FAvaStaggerTool::OnApply

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/AvaStaggerTool.h, строка 76 · prototype

```
void FAvaStaggerTool::OnApply()
```

[Разбор связанной реализации](symbols-0847.md#sym-846195)

<a id="sym-846244"></a>

## FAvaStaggerTool::ConvertTime

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/AvaStaggerTool.h, строка 78 · prototype

```
FFrameNumber FAvaStaggerTool::ConvertTime(FFrameTime InSourceTime) const
```

[Разбор связанной реализации](symbols-0847.md#sym-846202)

<a id="sym-846245"></a>

## FAvaStaggerTool::GetStartPosition

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/AvaStaggerTool.h, строка 81 · function

```
FFrameNumber FAvaStaggerTool::GetStartPosition(const TArray<InElementType> & InElements) const
```

AST · строки 81–114

```
83 Объявляет — FFrameNumber OutFrameNumber;
85 Выбор ветви — switch (Settings->ToolOptions.StartPosition)
87   Ветка EAvaSequencerStaggerStartPosition::FirstSelected
88     Если (!InElements.IsEmpty())
90       Записывает в OutFrameNumber значение InElements[0].OriginalFrame
92     Выходит из ближайшего цикла или switch — break;
94   Ветка EAvaSequencerStaggerStartPosition::FirstInTimeline
95     Вызывает FindFirstFrameInTimeline(InElements, OutFrameNumber)
96     Выходит из ближайшего цикла или switch — break;
98   Ветка EAvaSequencerStaggerStartPosition::Playhead
99     Записывает в OutFrameNumber значение Owner.GetOrCreateSequencer()->GetGlobalTime().Time.FrameNumber
100     Выходит из ближайшего цикла или switch — break;
102   Ветка EAvaSequencerStaggerStartPosition::PlaybackRange
103     Записывает в OutFrameNumber значение Owner.GetOrCreateSequencer()->GetPlaybackRange().GetLowerBoundValue()
104     Выходит из ближайшего цикла или switch — break;
106   Ветка EAvaSequencerStaggerStartPosition::SelectionRange
107     Записывает в OutFrameNumber значение Owner.GetOrCreateSequencer()->GetSelectionRange().GetLowerBoundValue()
108     Выходит из ближайшего цикла или switch — break;
111 Обновляет OutFrameNumber операцией += с ConvertTime(Settings->ToolOptions.Shift)
113 Возвращает OutFrameNumber
```

<a id="sym-846246"></a>

## FAvaStaggerTool::GetOperationRange

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/AvaStaggerTool.h, строка 116 · prototype

```
TRange<FFrameNumber> FAvaStaggerTool::GetOperationRange(const EAvaSequencerStaggerRange InRange) const
```

[Разбор связанной реализации](symbols-0847.md#sym-846203)

<a id="sym-846247"></a>

## FAvaStaggerTool::GetInterval

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/AvaStaggerTool.h, строка 118 · prototype

```
FFrameNumber FAvaStaggerTool::GetInterval(const FFrameNumber InRangeSize,const int32 InElementCount,const FFrameNumber InElementSize=0) const
```

[Разбор связанной реализации](symbols-0847.md#sym-846204)

<a id="sym-846248"></a>

## FAvaStaggerTool::GetBarElementOperationOffset

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/AvaStaggerTool.h, строка 120 · prototype

```
FFrameNumber FAvaStaggerTool::GetBarElementOperationOffset(const FAvaStaggerBarElement & InElement) const
```

[Разбор связанной реализации](symbols-0847.md#sym-846206)

<a id="sym-846249"></a>

## FAvaStaggerTool::CalculateBarElementFrameSpan

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/AvaStaggerTool.h, строка 122 · prototype

```
FFrameNumber FAvaStaggerTool::CalculateBarElementFrameSpan(const TArray<FAvaStaggerBarElement> & InElements,const int32 InStopIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0847.md#sym-846205)

<a id="sym-846250"></a>

## FAvaStaggerTool::CacheOriginalElements

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/AvaStaggerTool.h, строка 124 · prototype

```
void FAvaStaggerTool::CacheOriginalElements()
```

[Разбор связанной реализации](symbols-0847.md#sym-846207)

<a id="sym-846251"></a>

## FAvaStaggerTool::FindFirstBarStaggerPoint

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/AvaStaggerTool.h, строка 126 · prototype

```
FFrameNumber FAvaStaggerTool::FindFirstBarStaggerPoint() const
```

[Разбор связанной реализации](symbols-0847.md#sym-846208)

<a id="sym-846252"></a>

## FAvaStaggerTool::FindFirstKeyStaggerPoint

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/AvaStaggerTool.h, строка 127 · prototype

```
FFrameNumber FAvaStaggerTool::FindFirstKeyStaggerPoint() const
```

[Разбор связанной реализации](symbols-0847.md#sym-846209)

<a id="sym-846253"></a>

## FAvaStaggerTool::GatherSelectionBarElements

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/AvaStaggerTool.h, строка 129 · prototype

```
TArray<FAvaStaggerBarElement> FAvaStaggerTool::GatherSelectionBarElements(const TSharedPtr<UE::Sequencer::FSequencerSelection> & InSequencerSelection) const
```

Реализация для этой записи пока не установлена.

<a id="sym-846254"></a>

## FAvaStaggerTool::GatherSelectionKeyElements

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/AvaStaggerTool.h, строка 130 · prototype

```
TArray<FAvaStaggerKeyElement> FAvaStaggerTool::GatherSelectionKeyElements() const
```

Реализация для этой записи пока не установлена.

<a id="sym-846255"></a>

## FAvaStaggerTool::CalculateLocalCurveOffset

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/AvaStaggerTool.h, строка 132 · prototype

```
FFrameNumber FAvaStaggerTool::CalculateLocalCurveOffset(const float InCurveTime,const TRange<FFrameNumber> & InRange) const
```

[Разбор связанной реализации](symbols-0847.md#sym-846212)

<a id="sym-846256"></a>

## FAvaStaggerTool::FindNextStaggerLocation

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/AvaStaggerTool.h, строка 134 · prototype

```
FFrameNumber FAvaStaggerTool::FindNextStaggerLocation(const FAvaStaggerBarElement & InElement,const int32 InElementIndex,const FFrameNumber InFirstFrame,const FFrameNumber InCurrentFrame) const
```

[Разбор связанной реализации](symbols-0847.md#sym-846213)

<a id="sym-846257"></a>

## FAvaStaggerTool::FindNextStaggerLocation

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/AvaStaggerTool.h, строка 138 · prototype

```
FFrameNumber FAvaStaggerTool::FindNextStaggerLocation(const FAvaStaggerKeyElement & InElement,const int32 InElementIndex,const FFrameNumber InFirstFrame,const FFrameNumber InCurrentFrame) const
```

[Разбор связанной реализации](symbols-0847.md#sym-846214)

<a id="sym-846258"></a>

## FAvaStaggerTool::StaggerBarElements

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/AvaStaggerTool.h, строка 143 · prototype

```
void FAvaStaggerTool::StaggerBarElements()
```

[Разбор связанной реализации](symbols-0847.md#sym-846217)

<a id="sym-846259"></a>

## FAvaStaggerTool::StaggerKeyElements

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/AvaStaggerTool.h, строка 144 · prototype

```
void FAvaStaggerTool::StaggerKeyElements()
```

[Разбор связанной реализации](symbols-0847.md#sym-846218)

<a id="sym-846260"></a>

## FAvaStaggerTool::SetKeyElementTime

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/AvaStaggerTool.h, строка 146 · prototype

```
void FAvaStaggerTool::SetKeyElementTime(const FAvaStaggerKeyElement & InElement,const FFrameNumber InKeyTime)
```

[Разбор связанной реализации](symbols-0847.md#sym-846221)

<a id="sym-846261"></a>

## FAvaStaggerTool::FindFirstFrameInTimeline

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/AvaStaggerTool.h, строка 149 · function

```
void FAvaStaggerTool::FindFirstFrameInTimeline(const TArray<InElementType> & InElements,FFrameNumber & OutFrame)
```

AST · строки 149–160

```
151 Объявляет — bool bFound = false;
152 Перебор — for (const InElementType& Element : InElements)
154   Если (!bFound || Element.OriginalFrame < OutFrame)
156     Записывает в OutFrame значение Element.OriginalFrame
157     Записывает в bFound значение true
```

<a id="sym-846262"></a>

## FAvaSequencerStaggerOptions::operator ==

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/AvaStaggerToolSettings.h, строка 58 · function

```
bool FAvaSequencerStaggerOptions::operator ==(const FAvaSequencerStaggerOptions & InOther) const
```

AST · строки 58–73

```
60 Возвращает Distribution == InOther.Distribution && RandomSeed == InOther.RandomSeed && Range == InOther.Range && CustomRange == InOther.CustomRange && StartPosition == InOther.StartPosition && OperationPoint == InOther.OperationPoint && Interval == InOther.Interval && Shift == InOther.Shift && Grouping == InOther.Grouping && bUseCurve == InOther.bUseCurve && Curve.EditorCurveData == InOther.Curve.EditorCurveData && Curve.ExternalCurve == InOther.Curve.ExternalCurve && CurveOffset == InOther.CurveOffset
```

<a id="sym-846263"></a>

## FAvaSequencerStaggerOptions::operator !=

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/AvaStaggerToolSettings.h, строка 75 · function

```
bool FAvaSequencerStaggerOptions::operator !=(const FAvaSequencerStaggerOptions & InOther) const
```

AST · строки 75–78

```
77 Возвращает !(*this == InOther)
```

<a id="sym-846264"></a>

## UAvaSequencerStaggerSettings::UAvaSequencerStaggerSettings

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/AvaStaggerToolSettings.h, строка 123 · function

```
UAvaSequencerStaggerSettings::UAvaSequencerStaggerSettings()
```

AST · строки 123–128

```
125 Записывает в ToolOptions.RandomSeed значение FMath::Rand()
127 Вызывает ResetToolOptions()
```

<a id="sym-846265"></a>

## UAvaSequencerStaggerSettings::CanResetToolOptions

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/AvaStaggerToolSettings.h, строка 130 · function

```
bool UAvaSequencerStaggerSettings::CanResetToolOptions() const
```

AST · строки 130–133

```
132 Возвращает ToolOptions != FAvaSequencerStaggerOptions()
```

<a id="sym-846266"></a>

## UAvaSequencerStaggerSettings::ResetToolOptions

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/AvaStaggerToolSettings.h, строка 135 · function

```
void UAvaSequencerStaggerSettings::ResetToolOptions()
```

AST · строки 135–146

```
137 Объявляет — int32 PreviousRandomSeed = ToolOptions.RandomSeed;
138 Записывает в ToolOptions значение FAvaSequencerStaggerOptions()
139 Записывает в ToolOptions.RandomSeed значение PreviousRandomSeed
141 Если (FRichCurve* const RichCurve = ToolOptions.Curve.GetRichCurve())
143   Вызывает RichCurve->AddKey(0.f, 0.f)
144   Вызывает RichCurve->AddKey(1.f, 0.f)
```

<a id="sym-846267"></a>

## FAvaStaggerToolSettingsDetailsCustomization::MakeInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/Customization/AvaStaggerToolSettingsDetailsCustomization.cpp, строка 15 · function

```
TSharedRef<IDetailCustomization> FAvaStaggerToolSettingsDetailsCustomization::MakeInstance(const TWeakPtr<FAvaStaggerTool> InWeakTool)
```

AST · строки 15–18

```
17 Возвращает MakeShared<FAvaStaggerToolSettingsDetailsCustomization>(InWeakTool)
```

<a id="sym-846268"></a>

## FAvaStaggerToolSettingsDetailsCustomization::FAvaStaggerToolSettingsDetailsCustomization

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/Customization/AvaStaggerToolSettingsDetailsCustomization.cpp, строка 20 · function

```
FAvaStaggerToolSettingsDetailsCustomization::FAvaStaggerToolSettingsDetailsCustomization(const TWeakPtr<FAvaStaggerTool> & InWeakTool)
```

AST · строки 20–23

```
21 Инициализирует — : WeakTool(InWeakTool)
22 Пустое тело функции.
```

<a id="sym-846269"></a>

## FAvaStaggerToolSettingsDetailsCustomization::CustomizeDetails

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/Customization/AvaStaggerToolSettingsDetailsCustomization.cpp, строка 25 · function

```
void FAvaStaggerToolSettingsDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 25–85

```
27 Записывает в ToolOptionsProperty значение DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UAvaSequencerStaggerSettings, ToolOptions))
29 Записывает в UseCurveProperty значение ToolOptionsProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAvaSequencerStaggerOptions, bUseCurve))
30 Записывает в CurveProperty значение ToolOptionsProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAvaSequencerStaggerOptions, Curve))
31 Записывает в CurveOffsetProperty значение ToolOptionsProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAvaSequencerStaggerOptions, CurveOffset))
32 Записывает в DistributionProperty значение ToolOptionsProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAvaSequencerStaggerOptions, Distribution))
33 Записывает в RandomSeedProperty значение ToolOptionsProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAvaSequencerStaggerOptions, RandomSeed))
34 Записывает в RangeProperty значение ToolOptionsProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAvaSequencerStaggerOptions, Range))
35 Записывает в CustomRangeProperty значение ToolOptionsProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAvaSequencerStaggerOptions, CustomRange))
36 Записывает в StartPositionProperty значение ToolOptionsProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAvaSequencerStaggerOptions, StartPosition))
37 Записывает в OperationPointProperty значение ToolOptionsProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAvaSequencerStaggerOptions, OperationPoint))
38 Записывает в IntervalProperty значение ToolOptionsProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAvaSequencerStaggerOptions, Interval))
39 Записывает в ShiftProperty значение ToolOptionsProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAvaSequencerStaggerOptions, Shift))
40 Записывает в GroupingProperty значение ToolOptionsProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FAvaSequencerStaggerOptions, Grouping))
42 Объявляет — IDetailCategoryBuilder& OptionsCategory = DetailBuilder.EditCategory(TEXT("Stagger Tool Options"));
44 Объявляет — IDetailPropertyRow& DistributionPropertyRow = OptionsCategory.AddProperty(DistributionProperty);
45 Вызывает AddDistributionRow(DistributionPropertyRow, DistributionProperty.ToSharedRef())
47 Объявляет — IDetailPropertyRow& RandomSeedPropertyRow = OptionsCategory.AddProperty(RandomSeedProperty) .Visibility(TAttribute<EVisibility>::CreateSP(this, &FAvaStaggerToolSettingsDetailsCustomization::GetRandomSeedPropertyVisibility));
49 Вызывает AddRandomSeedRow(RandomSeedPropertyRow, RandomSeedProperty.ToSharedRef())
51 Объявляет — IDetailPropertyRow& RangePropertyRow = OptionsCategory.AddProperty(RangeProperty) .Visibility(TAttribute<EVisibility>::CreateSP(this, &FAvaStaggerToolSettingsDetailsCustomization::GetRangePropertyVisibility));
53 Вызывает AddRangeRow(RangePropertyRow, RangeProperty.ToSharedRef())
55 Объявляет — IDetailPropertyRow& CustomRangePropertyRow = OptionsCategory.AddProperty(CustomRangeProperty) .Visibility(TAttribute<EVisibility>::CreateSP(this, &FAvaStaggerToolSettingsDetailsCustomization::GetCustomRangePropertyVisibility));
57 Вызывает AddCustomIntSpinBoxRow(CustomRangePropertyRow, CustomRangeProperty.ToSharedRef())
59 Объявляет — IDetailPropertyRow& StartPositionPropertyRow = OptionsCategory.AddProperty(StartPositionProperty) .Visibility(TAttribute<EVisibility>::CreateSP(this, &FAvaStaggerToolSettingsDetailsCustomization::GetStartPositionPropertyVisibility));
61 Вызывает AddStartPositionRow(StartPositionPropertyRow, StartPositionProperty.ToSharedRef())
63 Объявляет — IDetailPropertyRow& OperationPointPropertyRow = OptionsCategory.AddProperty(OperationPointProperty) .Visibility(TAttribute<EVisibility>::CreateSP(this, &FAvaStaggerToolSettingsDetailsCustomization::GetOperationPointPropertyVisibility));
65 Вызывает AddOperationPointRow(OperationPointPropertyRow, OperationPointProperty.ToSharedRef())
67 Объявляет — IDetailPropertyRow& IntervalPropertyRow = OptionsCategory.AddProperty(IntervalProperty) .Visibility(TAttribute<EVisibility>::CreateSP(this, &FAvaStaggerToolSettingsDetailsCustomization::GetIntervalPropertyVisibility));
69 Вызывает AddCustomIntSpinBoxRow(IntervalPropertyRow, IntervalProperty.ToSharedRef())
71 Объявляет — IDetailPropertyRow& ShiftPropertyRow = OptionsCategory.AddProperty(ShiftProperty);
72 Вызывает AddCustomIntSpinBoxRow(ShiftPropertyRow, ShiftProperty.ToSharedRef())
74 Объявляет — IDetailPropertyRow& GroupingPropertyRow = OptionsCategory.AddProperty(GroupingProperty);
75 Вызывает AddCustomIntSpinBoxRow(GroupingPropertyRow, GroupingProperty.ToSharedRef())
77 Вызывает OptionsCategory.AddProperty(UseCurveProperty)
79 Вызывает OptionsCategory.AddProperty(CurveProperty) .Visibility(TAttribute<EVisibility>::CreateSP(this, &FAvaStaggerToolSettingsDetailsCustomization::GetCurvePropertyVisibility))
82 Объявляет — IDetailPropertyRow& CurveOffsetPropertyRow = OptionsCategory.AddProperty(CurveOffsetProperty) .Visibility(TAttribute<EVisibility>::CreateSP(this, &FAvaStaggerToolSettingsDetailsCustomization::GetCurveOffsetPropertyVisibility));
84 Вызывает AddCustomFloatSpinBoxRow(CurveOffsetPropertyRow, CurveOffsetProperty.ToSharedRef())
```

<a id="sym-846270"></a>

## FAvaStaggerToolSettingsDetailsCustomization::GetDistributionPropertyValue

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/Customization/AvaStaggerToolSettingsDetailsCustomization.cpp, строка 87 · function

```
EAvaSequencerStaggerDistribution FAvaStaggerToolSettingsDetailsCustomization::GetDistributionPropertyValue() const
```

AST · строки 87–92

```
89 Объявляет — uint8 Value = 0;
90 Вызывает DistributionProperty->GetValue(Value)
91 Возвращает static_cast<EAvaSequencerStaggerDistribution>(Value)
```

<a id="sym-846271"></a>

## FAvaStaggerToolSettingsDetailsCustomization::GetRangePropertyValue

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/Customization/AvaStaggerToolSettingsDetailsCustomization.cpp, строка 94 · function

```
EAvaSequencerStaggerRange FAvaStaggerToolSettingsDetailsCustomization::GetRangePropertyValue() const
```

AST · строки 94–99

```
96 Объявляет — uint8 Value = 0;
97 Вызывает RangeProperty->GetValue(Value)
98 Возвращает static_cast<EAvaSequencerStaggerRange>(Value)
```

<a id="sym-846272"></a>

## FAvaStaggerToolSettingsDetailsCustomization::GetStartPositionPropertyValue

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/Customization/AvaStaggerToolSettingsDetailsCustomization.cpp, строка 101 · function

```
EAvaSequencerStaggerStartPosition FAvaStaggerToolSettingsDetailsCustomization::GetStartPositionPropertyValue() const
```

AST · строки 101–106

```
103 Объявляет — uint8 Value = 0;
104 Вызывает StartPositionProperty->GetValue(Value)
105 Возвращает static_cast<EAvaSequencerStaggerStartPosition>(Value)
```

<a id="sym-846273"></a>

## FAvaStaggerToolSettingsDetailsCustomization::GetOperationPointPropertyValue

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/Customization/AvaStaggerToolSettingsDetailsCustomization.cpp, строка 108 · function

```
float FAvaStaggerToolSettingsDetailsCustomization::GetOperationPointPropertyValue() const
```

AST · строки 108–113

```
110 Объявляет — float Value = 0;
111 Вызывает OperationPointProperty->GetValue(Value)
112 Возвращает Value
```

<a id="sym-846274"></a>

## FAvaStaggerToolSettingsDetailsCustomization::GetUseCurvePropertyValue

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/Customization/AvaStaggerToolSettingsDetailsCustomization.cpp, строка 115 · function

```
bool FAvaStaggerToolSettingsDetailsCustomization::GetUseCurvePropertyValue() const
```

AST · строки 115–120

```
117 Объявляет — bool Value = false;
118 Вызывает UseCurveProperty->GetValue(Value)
119 Возвращает Value
```

<a id="sym-846275"></a>

## FAvaStaggerToolSettingsDetailsCustomization::GetCurvePropertyVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/Customization/AvaStaggerToolSettingsDetailsCustomization.cpp, строка 122 · function

```
EVisibility FAvaStaggerToolSettingsDetailsCustomization::GetCurvePropertyVisibility() const
```

AST · строки 122–125

```
124 Возвращает GetUseCurvePropertyValue() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-846276"></a>

## FAvaStaggerToolSettingsDetailsCustomization::GetCurveOffsetPropertyVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/Customization/AvaStaggerToolSettingsDetailsCustomization.cpp, строка 127 · function

```
EVisibility FAvaStaggerToolSettingsDetailsCustomization::GetCurveOffsetPropertyVisibility() const
```

AST · строки 127–130

```
129 Возвращает GetUseCurvePropertyValue() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-846277"></a>

## FAvaStaggerToolSettingsDetailsCustomization::GetRandomSeedPropertyVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/Customization/AvaStaggerToolSettingsDetailsCustomization.cpp, строка 132 · function

```
EVisibility FAvaStaggerToolSettingsDetailsCustomization::GetRandomSeedPropertyVisibility() const
```

AST · строки 132–137

```
134 Объявляет — const EAvaSequencerStaggerDistribution DistributionValue = GetDistributionPropertyValue();
135 Возвращает (DistributionValue == EAvaSequencerStaggerDistribution::Random) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-846278"></a>

## FAvaStaggerToolSettingsDetailsCustomization::GetIntervalPropertyVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/Customization/AvaStaggerToolSettingsDetailsCustomization.cpp, строка 139 · function

```
EVisibility FAvaStaggerToolSettingsDetailsCustomization::GetIntervalPropertyVisibility() const
```

AST · строки 139–144

```
141 Объявляет — const EAvaSequencerStaggerDistribution DistributionValue = GetDistributionPropertyValue();
142 Возвращает (DistributionValue != EAvaSequencerStaggerDistribution::Range && DistributionValue != EAvaSequencerStaggerDistribution::Random) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-846279"></a>

## FAvaStaggerToolSettingsDetailsCustomization::GetShiftPropertyVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/Customization/AvaStaggerToolSettingsDetailsCustomization.cpp, строка 146 · function

```
EVisibility FAvaStaggerToolSettingsDetailsCustomization::GetShiftPropertyVisibility() const
```

AST · строки 146–151

```
148 Объявляет — const EAvaSequencerStaggerDistribution DistributionValue = GetDistributionPropertyValue();
149 Возвращает (DistributionValue != EAvaSequencerStaggerDistribution::Range) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-846280"></a>

## FAvaStaggerToolSettingsDetailsCustomization::GetRangePropertyVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/Customization/AvaStaggerToolSettingsDetailsCustomization.cpp, строка 153 · function

```
EVisibility FAvaStaggerToolSettingsDetailsCustomization::GetRangePropertyVisibility() const
```

AST · строки 153–158

```
155 Объявляет — const EAvaSequencerStaggerDistribution DistributionValue = GetDistributionPropertyValue();
156 Возвращает (GetUseCurvePropertyValue() || DistributionValue == EAvaSequencerStaggerDistribution::Range || DistributionValue == EAvaSequencerStaggerDistribution::Random) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-846281"></a>

## FAvaStaggerToolSettingsDetailsCustomization::GetCustomRangePropertyVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/Customization/AvaStaggerToolSettingsDetailsCustomization.cpp, строка 160 · function

```
EVisibility FAvaStaggerToolSettingsDetailsCustomization::GetCustomRangePropertyVisibility() const
```

AST · строки 160–165

```
162 Объявляет — const EAvaSequencerStaggerRange RangeValue = GetRangePropertyValue();
163 Возвращает (GetRangePropertyVisibility() == EVisibility::Visible && RangeValue == EAvaSequencerStaggerRange::Custom) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-846282"></a>

## FAvaStaggerToolSettingsDetailsCustomization::GetStartPositionPropertyVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/Customization/AvaStaggerToolSettingsDetailsCustomization.cpp, строка 167 · function

```
EVisibility FAvaStaggerToolSettingsDetailsCustomization::GetStartPositionPropertyVisibility() const
```

AST · строки 167–172

```
169 Объявляет — const EAvaSequencerStaggerDistribution TypeValue = GetDistributionPropertyValue();
170 Возвращает (TypeValue != EAvaSequencerStaggerDistribution::Range && TypeValue != EAvaSequencerStaggerDistribution::Random) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-846283"></a>

## FAvaStaggerToolSettingsDetailsCustomization::GetOperationPointPropertyVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/Customization/AvaStaggerToolSettingsDetailsCustomization.cpp, строка 174 · function

```
EVisibility FAvaStaggerToolSettingsDetailsCustomization::GetOperationPointPropertyVisibility() const
```

AST · строки 174–189

```
177 Если (WeakTool.IsValid() && WeakTool.Pin()->IsKeySelection())
179   Возвращает EVisibility::Collapsed
182 Объявляет — const EAvaSequencerStaggerDistribution DistributionValue = GetDistributionPropertyValue();
183 Если (DistributionValue == EAvaSequencerStaggerDistribution::Random)
185   Возвращает EVisibility::Collapsed
188 Возвращает EVisibility::Visible
```

<a id="sym-846284"></a>

## CreateSpinBox

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/Customization/AvaStaggerToolSettingsDetailsCustomization.cpp, строка 192 · function

```
TSharedRef<SWidget> CreateSpinBox(const TWeakPtr<FAvaStaggerTool> & InWeakTool,const TSharedRef<IPropertyHandle> InProperty)
```

AST · строки 192–244

```
194 Объявляет — const TWeakPtr<IPropertyHandle> WeakProperty = InProperty;
196 Объявляет — auto GetMetaDataValue = [&InProperty](const FName InKey) -> TOptional<InValueType> { if (std::is_integral_v<InValueType>) { return InProperty->HasMetaData(InKey) ? InProperty->GetIntMetaData(InKey) : TOptional<InValueType>(); } if (std::is_floating_point_v<InValueType>) { return InProperty->HasMetaData(InKey) ? InProperty->GetFloatMetaData(InKey) : TOptional<InValueType>(); } return TOptional<InValueType>(); };
208 Объявляет — const TOptional<InValueType> ClampMinValue = GetMetaDataValue(TEXT("ClampMin"));
209 Объявляет — const TOptional<InValueType> ClampMaxValue = GetMetaDataValue(TEXT("ClampMax"));
210 Объявляет — const TOptional<InValueType> UIMinValue = GetMetaDataValue(TEXT("UIMin"));
211 Объявляет — const TOptional<InValueType> UIMaxValue = GetMetaDataValue(TEXT("UIMax"));
213 Возвращает SNew(SSpinBox<InValueType>) .Font(IDetailLayoutBuilder::GetDetailFont()) .MinValue(ClampMinValue) .MaxValue(ClampMaxValue) .MinSliderValue(UIMinValue) .MaxSliderValue(UIMaxValue) .ShiftMultiplier(2.0f) // Default is 10.0f .CtrlMultiplier(0.05f) // Default is 0.1f .Value_Lambda([WeakProperty]() { InValueType OutValue = 0; if (const TSharedPtr<IPropertyHandle> Property = WeakProperty.Pin()) { Property->GetValue(OutValue); } return OutValue; }) .OnValueChanged_Lambda([WeakProperty](const InValueType InNewValue) { if (const TSharedPtr<IPropertyHandle> Property = WeakProperty.Pin()) { Property->SetValue(InNewValue); } }) .OnValueCommitted_Lambda([InWeakTool, WeakProperty](const InValueType InNewValue, const ETextCommit::Type InCommitType) { if (const TSharedPtr<IPropertyHandle> Property = WeakProperty.Pin()) { Property->SetValue(InNewValue); } })
```

<a id="sym-846285"></a>

## CreateSpinBox::__anon9ec91df20102

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/Customization/AvaStaggerToolSettingsDetailsCustomization.cpp, строка 197 · function

```
TOptional<InValueType> CreateSpinBox::__anon9ec91df20102(const FName InKey)
```

Лямбда AST · строки 197–207

```
196 Захват лямбды — [&InProperty]
198 Если (std::is_integral_v<InValueType>)
200   Возвращает InProperty->HasMetaData(InKey) ? InProperty->GetIntMetaData(InKey) : TOptional<InValueType>()
202 Если (std::is_floating_point_v<InValueType>)
204   Возвращает InProperty->HasMetaData(InKey) ? InProperty->GetFloatMetaData(InKey) : TOptional<InValueType>()
206 Возвращает TOptional<InValueType>()
```

<a id="sym-846286"></a>

## CreateSpinBox::__anon9ec91df20202

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/Customization/AvaStaggerToolSettingsDetailsCustomization.cpp, строка 222 · function

```
CreateSpinBox::__anon9ec91df20202()
```

Лямбда AST · строки 222–229

```
221 Захват лямбды — [WeakProperty]
223 Объявляет — InValueType OutValue = 0;
224 Если (const TSharedPtr<IPropertyHandle> Property = WeakProperty.Pin())
226   Вызывает Property->GetValue(OutValue)
228 Возвращает OutValue
```

<a id="sym-846287"></a>

## CreateSpinBox::__anon9ec91df20302

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/Customization/AvaStaggerToolSettingsDetailsCustomization.cpp, строка 231 · function

```
CreateSpinBox::__anon9ec91df20302(const InValueType InNewValue)
```

Лямбда AST · строки 231–236

```
230 Захват лямбды — [WeakProperty]
232 Если (const TSharedPtr<IPropertyHandle> Property = WeakProperty.Pin())
234   Вызывает Property->SetValue(InNewValue)
```

<a id="sym-846288"></a>

## CreateSpinBox::__anon9ec91df20402

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/Customization/AvaStaggerToolSettingsDetailsCustomization.cpp, строка 238 · function

```
CreateSpinBox::__anon9ec91df20402(const InValueType InNewValue, const ETextCommit::Type InCommitType)
```

Лямбда AST · строки 238–243

```
237 Захват лямбды — [InWeakTool, WeakProperty]
239 Если (const TSharedPtr<IPropertyHandle> Property = WeakProperty.Pin())
241   Вызывает Property->SetValue(InNewValue)
```

<a id="sym-846289"></a>

## FAvaStaggerToolSettingsDetailsCustomization::AddCustomIntSpinBoxRow

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/Customization/AvaStaggerToolSettingsDetailsCustomization.cpp, строка 246 · function

```
void FAvaStaggerToolSettingsDetailsCustomization::AddCustomIntSpinBoxRow(IDetailPropertyRow & PropertyRow,const TSharedRef<IPropertyHandle> InProperty)
```

AST · строки 246–257

```
248 Операция — PropertyRow.CustomWidget() .NameContent() [ InProperty->CreatePropertyNameWidget() ] .ValueContent() [ CreateSpinBox<int32>(WeakTool, InProperty) ]
```

<a id="sym-846290"></a>

## FAvaStaggerToolSettingsDetailsCustomization::AddCustomFloatSpinBoxRow

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/Customization/AvaStaggerToolSettingsDetailsCustomization.cpp, строка 259 · function

```
void FAvaStaggerToolSettingsDetailsCustomization::AddCustomFloatSpinBoxRow(IDetailPropertyRow & PropertyRow,const TSharedRef<IPropertyHandle> InProperty)
```

AST · строки 259–270

```
261 Операция — PropertyRow.CustomWidget() .NameContent() [ InProperty->CreatePropertyNameWidget() ] .ValueContent() [ CreateSpinBox<float>(WeakTool, InProperty) ]
```

<a id="sym-846291"></a>

## FAvaStaggerToolSettingsDetailsCustomization::AddDistributionRow

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/Customization/AvaStaggerToolSettingsDetailsCustomization.cpp, строка 272 · function

```
void FAvaStaggerToolSettingsDetailsCustomization::AddDistributionRow(IDetailPropertyRow & PropertyRow,const TSharedRef<IPropertyHandle> & InProperty)
```

AST · строки 272–283

```
274 Операция — PropertyRow.CustomWidget() .NameContent() [ InProperty->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SAvaStaggerSettingsRadioGroup<EAvaSequencerStaggerDistribution>, InProperty) ]
```

<a id="sym-846292"></a>

## FAvaStaggerToolSettingsDetailsCustomization::AddRandomSeedRow

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/Customization/AvaStaggerToolSettingsDetailsCustomization.cpp, строка 285 · function

```
void FAvaStaggerToolSettingsDetailsCustomization::AddRandomSeedRow(IDetailPropertyRow & PropertyRow,const TSharedRef<IPropertyHandle> & InProperty)
```

AST · строки 285–317

```
287 Операция — PropertyRow.CustomWidget() .NameContent() [ InProperty->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .Padding(FMargin(0.f, 0.f, 5.f, 0.f)) [ CreateSpinBox<int32>(WeakTool, InProperty) ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ SNew(SButton) .TextStyle(FAppStyle::Get(), TEXT("SmallText")) .Text(LOCTEXT("GenerateRandomSeedLabel", "Generate")) .OnClicked_Lambda([this]() { RandomSeedProperty->SetValue(FMath::Rand()); return FReply::Handled(); }) ] ]
```

<a id="sym-846293"></a>

## FAvaStaggerToolSettingsDetailsCustomization::AddRandomSeedRow::__anon9ec91df20502

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/Customization/AvaStaggerToolSettingsDetailsCustomization.cpp, строка 311 · function

```
FAvaStaggerToolSettingsDetailsCustomization::AddRandomSeedRow::__anon9ec91df20502()
```

Лямбда AST · строки 311–314

```
310 Захват лямбды — [this]
312 Вызывает RandomSeedProperty->SetValue(FMath::Rand())
313 Возвращает FReply::Handled()
```

<a id="sym-846294"></a>

## FAvaStaggerToolSettingsDetailsCustomization::AddRangeRow

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/Customization/AvaStaggerToolSettingsDetailsCustomization.cpp, строка 319 · function

```
void FAvaStaggerToolSettingsDetailsCustomization::AddRangeRow(IDetailPropertyRow & PropertyRow,const TSharedRef<IPropertyHandle> & InProperty)
```

AST · строки 319–330

```
321 Операция — PropertyRow.CustomWidget() .NameContent() [ InProperty->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SAvaStaggerSettingsRadioGroup<EAvaSequencerStaggerRange>, InProperty) ]
```

<a id="sym-846295"></a>

## FAvaStaggerToolSettingsDetailsCustomization::AddStartPositionRow

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/Customization/AvaStaggerToolSettingsDetailsCustomization.cpp, строка 332 · function

```
void FAvaStaggerToolSettingsDetailsCustomization::AddStartPositionRow(IDetailPropertyRow & PropertyRow,const TSharedRef<IPropertyHandle> & InProperty)
```

AST · строки 332–343

```
334 Операция — PropertyRow.CustomWidget() .NameContent() [ InProperty->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SAvaStaggerSettingsRadioGroup<EAvaSequencerStaggerStartPosition>, InProperty) ]
```

<a id="sym-846296"></a>

## FAvaStaggerToolSettingsDetailsCustomization::AddOperationPointRow

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/Customization/AvaStaggerToolSettingsDetailsCustomization.cpp, строка 345 · function

```
void FAvaStaggerToolSettingsDetailsCustomization::AddOperationPointRow(IDetailPropertyRow & PropertyRow,const TSharedRef<IPropertyHandle> & InProperty)
```

AST · строки 345–357

```
347 Операция — PropertyRow.CustomWidget() .NameContent() [ InProperty->CreatePropertyNameWidget() ] .ValueContent() .HAlign(HAlign_Fill) [ SNew(SAvaStaggerOperationPoint, InProperty) ]
```

<a id="sym-846297"></a>

## FAvaStaggerToolSettingsDetailsCustomization::MakeInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/Customization/AvaStaggerToolSettingsDetailsCustomization.h, строка 16 · prototype

```
TSharedRef<IDetailCustomization> FAvaStaggerToolSettingsDetailsCustomization::MakeInstance(const TWeakPtr<FAvaStaggerTool> InWeakTool)
```

[Разбор связанной реализации](symbols-0847.md#sym-846267)

<a id="sym-846298"></a>

## FAvaStaggerToolSettingsDetailsCustomization::FAvaStaggerToolSettingsDetailsCustomization

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/Customization/AvaStaggerToolSettingsDetailsCustomization.h, строка 18 · prototype

```
FAvaStaggerToolSettingsDetailsCustomization::FAvaStaggerToolSettingsDetailsCustomization(const TWeakPtr<FAvaStaggerTool> & InWeakTool)
```

[Разбор связанной реализации](symbols-0847.md#sym-846268)

<a id="sym-846299"></a>

## FAvaStaggerToolSettingsDetailsCustomization::~FAvaStaggerToolSettingsDetailsCustomization

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/Customization/AvaStaggerToolSettingsDetailsCustomization.h, строка 19 · function

```
FAvaStaggerToolSettingsDetailsCustomization::~FAvaStaggerToolSettingsDetailsCustomization()
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-846300"></a>

## FAvaStaggerToolSettingsDetailsCustomization::CustomizeDetails

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/Customization/AvaStaggerToolSettingsDetailsCustomization.h, строка 22 · prototype

```
void FAvaStaggerToolSettingsDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0847.md#sym-846269)

Комментарий исходника

```
~ Begin IDetailCustomization
```

<a id="sym-846301"></a>

## FAvaStaggerToolSettingsDetailsCustomization::GetDistributionPropertyValue

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/Customization/AvaStaggerToolSettingsDetailsCustomization.h, строка 26 · prototype

```
EAvaSequencerStaggerDistribution FAvaStaggerToolSettingsDetailsCustomization::GetDistributionPropertyValue() const
```

[Разбор связанной реализации](symbols-0847.md#sym-846270)

<a id="sym-846302"></a>

## FAvaStaggerToolSettingsDetailsCustomization::GetRangePropertyValue

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/Customization/AvaStaggerToolSettingsDetailsCustomization.h, строка 27 · prototype

```
EAvaSequencerStaggerRange FAvaStaggerToolSettingsDetailsCustomization::GetRangePropertyValue() const
```

[Разбор связанной реализации](symbols-0847.md#sym-846271)

<a id="sym-846303"></a>

## FAvaStaggerToolSettingsDetailsCustomization::GetStartPositionPropertyValue

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/Customization/AvaStaggerToolSettingsDetailsCustomization.h, строка 28 · prototype

```
EAvaSequencerStaggerStartPosition FAvaStaggerToolSettingsDetailsCustomization::GetStartPositionPropertyValue() const
```

[Разбор связанной реализации](symbols-0847.md#sym-846272)

<a id="sym-846304"></a>

## FAvaStaggerToolSettingsDetailsCustomization::GetOperationPointPropertyValue

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/Customization/AvaStaggerToolSettingsDetailsCustomization.h, строка 29 · prototype

```
float FAvaStaggerToolSettingsDetailsCustomization::GetOperationPointPropertyValue() const
```

[Разбор связанной реализации](symbols-0847.md#sym-846273)

<a id="sym-846305"></a>

## FAvaStaggerToolSettingsDetailsCustomization::GetUseCurvePropertyValue

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/Customization/AvaStaggerToolSettingsDetailsCustomization.h, строка 30 · prototype

```
bool FAvaStaggerToolSettingsDetailsCustomization::GetUseCurvePropertyValue() const
```

[Разбор связанной реализации](symbols-0847.md#sym-846274)

<a id="sym-846306"></a>

## FAvaStaggerToolSettingsDetailsCustomization::GetCurvePropertyVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/Customization/AvaStaggerToolSettingsDetailsCustomization.h, строка 32 · prototype

```
EVisibility FAvaStaggerToolSettingsDetailsCustomization::GetCurvePropertyVisibility() const
```

[Разбор связанной реализации](symbols-0847.md#sym-846275)

<a id="sym-846307"></a>

## FAvaStaggerToolSettingsDetailsCustomization::GetCurveOffsetPropertyVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/Customization/AvaStaggerToolSettingsDetailsCustomization.h, строка 33 · prototype

```
EVisibility FAvaStaggerToolSettingsDetailsCustomization::GetCurveOffsetPropertyVisibility() const
```

[Разбор связанной реализации](symbols-0847.md#sym-846276)

<a id="sym-846308"></a>

## FAvaStaggerToolSettingsDetailsCustomization::GetRandomSeedPropertyVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/Customization/AvaStaggerToolSettingsDetailsCustomization.h, строка 34 · prototype

```
EVisibility FAvaStaggerToolSettingsDetailsCustomization::GetRandomSeedPropertyVisibility() const
```

[Разбор связанной реализации](symbols-0847.md#sym-846277)

<a id="sym-846309"></a>

## FAvaStaggerToolSettingsDetailsCustomization::GetIntervalPropertyVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/Customization/AvaStaggerToolSettingsDetailsCustomization.h, строка 35 · prototype

```
EVisibility FAvaStaggerToolSettingsDetailsCustomization::GetIntervalPropertyVisibility() const
```

[Разбор связанной реализации](symbols-0847.md#sym-846278)

<a id="sym-846310"></a>

## FAvaStaggerToolSettingsDetailsCustomization::GetShiftPropertyVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/Customization/AvaStaggerToolSettingsDetailsCustomization.h, строка 36 · prototype

```
EVisibility FAvaStaggerToolSettingsDetailsCustomization::GetShiftPropertyVisibility() const
```

[Разбор связанной реализации](symbols-0847.md#sym-846279)

<a id="sym-846311"></a>

## FAvaStaggerToolSettingsDetailsCustomization::GetRangePropertyVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/Customization/AvaStaggerToolSettingsDetailsCustomization.h, строка 37 · prototype

```
EVisibility FAvaStaggerToolSettingsDetailsCustomization::GetRangePropertyVisibility() const
```

[Разбор связанной реализации](symbols-0847.md#sym-846280)

<a id="sym-846312"></a>

## FAvaStaggerToolSettingsDetailsCustomization::GetCustomRangePropertyVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/Customization/AvaStaggerToolSettingsDetailsCustomization.h, строка 38 · prototype

```
EVisibility FAvaStaggerToolSettingsDetailsCustomization::GetCustomRangePropertyVisibility() const
```

[Разбор связанной реализации](symbols-0847.md#sym-846281)

<a id="sym-846313"></a>

## FAvaStaggerToolSettingsDetailsCustomization::GetStartPositionPropertyVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/Customization/AvaStaggerToolSettingsDetailsCustomization.h, строка 39 · prototype

```
EVisibility FAvaStaggerToolSettingsDetailsCustomization::GetStartPositionPropertyVisibility() const
```

[Разбор связанной реализации](symbols-0847.md#sym-846282)

<a id="sym-846314"></a>

## FAvaStaggerToolSettingsDetailsCustomization::GetOperationPointPropertyVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/Customization/AvaStaggerToolSettingsDetailsCustomization.h, строка 40 · prototype

```
EVisibility FAvaStaggerToolSettingsDetailsCustomization::GetOperationPointPropertyVisibility() const
```

[Разбор связанной реализации](symbols-0847.md#sym-846283)

<a id="sym-846315"></a>

## FAvaStaggerToolSettingsDetailsCustomization::AddCustomIntSpinBoxRow

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/Customization/AvaStaggerToolSettingsDetailsCustomization.h, строка 42 · prototype

```
void FAvaStaggerToolSettingsDetailsCustomization::AddCustomIntSpinBoxRow(IDetailPropertyRow & PropertyRow,const TSharedRef<IPropertyHandle> InProperty)
```

[Разбор связанной реализации](symbols-0847.md#sym-846289)

<a id="sym-846316"></a>

## FAvaStaggerToolSettingsDetailsCustomization::AddCustomFloatSpinBoxRow

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/Customization/AvaStaggerToolSettingsDetailsCustomization.h, строка 43 · prototype

```
void FAvaStaggerToolSettingsDetailsCustomization::AddCustomFloatSpinBoxRow(IDetailPropertyRow & PropertyRow,const TSharedRef<IPropertyHandle> InProperty)
```

[Разбор связанной реализации](symbols-0847.md#sym-846290)

<a id="sym-846317"></a>

## FAvaStaggerToolSettingsDetailsCustomization::AddDistributionRow

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/Customization/AvaStaggerToolSettingsDetailsCustomization.h, строка 45 · prototype

```
void FAvaStaggerToolSettingsDetailsCustomization::AddDistributionRow(IDetailPropertyRow & PropertyRow,const TSharedRef<IPropertyHandle> & InProperty)
```

[Разбор связанной реализации](symbols-0847.md#sym-846291)

<a id="sym-846318"></a>

## FAvaStaggerToolSettingsDetailsCustomization::AddRandomSeedRow

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/Customization/AvaStaggerToolSettingsDetailsCustomization.h, строка 46 · prototype

```
void FAvaStaggerToolSettingsDetailsCustomization::AddRandomSeedRow(IDetailPropertyRow & PropertyRow,const TSharedRef<IPropertyHandle> & InProperty)
```

[Разбор связанной реализации](symbols-0847.md#sym-846292)

<a id="sym-846319"></a>

## FAvaStaggerToolSettingsDetailsCustomization::AddRangeRow

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/Customization/AvaStaggerToolSettingsDetailsCustomization.h, строка 47 · prototype

```
void FAvaStaggerToolSettingsDetailsCustomization::AddRangeRow(IDetailPropertyRow & PropertyRow,const TSharedRef<IPropertyHandle> & InProperty)
```

[Разбор связанной реализации](symbols-0847.md#sym-846294)

<a id="sym-846320"></a>

## FAvaStaggerToolSettingsDetailsCustomization::AddStartPositionRow

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/Customization/AvaStaggerToolSettingsDetailsCustomization.h, строка 48 · prototype

```
void FAvaStaggerToolSettingsDetailsCustomization::AddStartPositionRow(IDetailPropertyRow & PropertyRow,const TSharedRef<IPropertyHandle> & InProperty)
```

[Разбор связанной реализации](symbols-0847.md#sym-846295)

<a id="sym-846321"></a>

## FAvaStaggerToolSettingsDetailsCustomization::AddOperationPointRow

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/Customization/AvaStaggerToolSettingsDetailsCustomization.h, строка 49 · prototype

```
void FAvaStaggerToolSettingsDetailsCustomization::AddOperationPointRow(IDetailPropertyRow & PropertyRow,const TSharedRef<IPropertyHandle> & InProperty)
```

[Разбор связанной реализации](symbols-0847.md#sym-846296)

<a id="sym-846322"></a>

## SAvaStaggerOperationPoint::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/Widgets/SAvaStaggerOperationPoint.cpp, строка 12 · function

```
void SAvaStaggerOperationPoint::Construct(const FArguments & InArgs,const TWeakPtr<IPropertyHandle> & InWeakProperty)
```

AST · строки 12–89

```
14 Записывает в WeakProperty значение InWeakProperty
16 Объявляет — const TSharedRef<SCheckBox> LeftButton = CreateButton(0.f, TEXT("HorizontalAlignment_Left"));
17 Вызывает Buttons.Add(LeftButton)
19 Объявляет — const TSharedRef<SCheckBox> CenterButton = CreateButton(0.5f, TEXT("HorizontalAlignment_Center"));
20 Вызывает Buttons.Add(CenterButton)
22 Объявляет — const TSharedRef<SCheckBox> RightButton = CreateButton(1.f, TEXT("HorizontalAlignment_Right"));
23 Вызывает Buttons.Add(RightButton)
25 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(1.f, 0.f)) [ SNew(SBox) .WidthOverride(124.f) [ SNew(SSpinBox<float>) .Font(IDetailLayoutBuilder::GetDetailFont()) .MinValue(0.f) .MaxValue(1.f) .MinSliderValue(0.f) .MaxSliderValue(1.f) .Value_Lambda([this]() { float OutValue = 0; if (const TSharedPtr<IPropertyHandle> Property = WeakProperty.Pin()) { Property->GetValue(OutValue); } return OutValue; }) .OnValueChanged_Lambda([this](const float InNewValue) { if (const TSharedPtr<IPropertyHandle> Property = WeakProperty.Pin()) { Property->SetValue(InNewValue); } }) .OnValueCommitted_Lambda([this](const float InNewValue, const ETextCommit::Type InCommitType) { if (const TSharedPtr<IPropertyHandle> Property = WeakProperty.Pin()) { Property->SetValue(InNewValue); } }) ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(1.f, 0.f)) [ LeftButton ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(1.f, 0.f)) [ CenterButton ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(1.f, 0.f)) [ RightButton ] ]
```

<a id="sym-846323"></a>

## SAvaStaggerOperationPoint::Construct::__anon039118500102

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/Widgets/SAvaStaggerOperationPoint.cpp, строка 43 · function

```
SAvaStaggerOperationPoint::Construct::__anon039118500102()
```

Лямбда AST · строки 43–50

```
42 Захват лямбды — [this]
44 Объявляет — float OutValue = 0;
45 Если (const TSharedPtr<IPropertyHandle> Property = WeakProperty.Pin())
47   Вызывает Property->GetValue(OutValue)
49 Возвращает OutValue
```

<a id="sym-846324"></a>

## SAvaStaggerOperationPoint::Construct::__anon039118500202

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/Widgets/SAvaStaggerOperationPoint.cpp, строка 52 · function

```
SAvaStaggerOperationPoint::Construct::__anon039118500202(const float InNewValue)
```

Лямбда AST · строки 52–57

```
51 Захват лямбды — [this]
53 Если (const TSharedPtr<IPropertyHandle> Property = WeakProperty.Pin())
55   Вызывает Property->SetValue(InNewValue)
```

<a id="sym-846325"></a>

## SAvaStaggerOperationPoint::Construct::__anon039118500302

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/Widgets/SAvaStaggerOperationPoint.cpp, строка 59 · function

```
SAvaStaggerOperationPoint::Construct::__anon039118500302(const float InNewValue, const ETextCommit::Type InCommitType)
```

Лямбда AST · строки 59–64

```
58 Захват лямбды — [this]
60 Если (const TSharedPtr<IPropertyHandle> Property = WeakProperty.Pin())
62   Вызывает Property->SetValue(InNewValue)
```

<a id="sym-846326"></a>

## SAvaStaggerOperationPoint::CreateButton

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/Widgets/SAvaStaggerOperationPoint.cpp, строка 91 · function

```
TSharedRef<SCheckBox> SAvaStaggerOperationPoint::CreateButton(const float InValue,const FName InImageBrushName)
```

AST · строки 91–123

```
93 Возвращает SNew(SCheckBox) .Type(ESlateCheckBoxType::ToggleButton) .Style(&FAppStyle::Get().GetWidgetStyle<FCheckBoxStyle>(TEXT("Sequencer.Outliner.ToggleButton"))) .HAlign(HAlign_Center) .Padding(FMargin(4.f, 3.f)) .IsChecked_Lambda([this, InValue]() -> ECheckBoxState { float Value = 0.f; WeakProperty.Pin()->GetValue(Value); return InValue == Value ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this, InValue](const ECheckBoxState InCheckBoxState) { if (const TSharedPtr<IPropertyHandle> Property = WeakProperty.Pin()) { Property->SetValue(InValue); } }) [ SNew(SBox) .WidthOverride(14.f) .HeightOverride(14.f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::GetBrush(InImageBrushName)) ] ]
```

<a id="sym-846327"></a>

## SAvaStaggerOperationPoint::CreateButton::__anon039118500402

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/Widgets/SAvaStaggerOperationPoint.cpp, строка 99 · function

```
ECheckBoxState SAvaStaggerOperationPoint::CreateButton::__anon039118500402()
```

Лямбда AST · строки 99–103

```
98 Захват лямбды — [this, InValue]
100 Объявляет — float Value = 0.f;
101 Вызывает WeakProperty.Pin()->GetValue(Value)
102 Возвращает InValue == Value ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-846328"></a>

## SAvaStaggerOperationPoint::CreateButton::__anon039118500502

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/Widgets/SAvaStaggerOperationPoint.cpp, строка 105 · function

```
SAvaStaggerOperationPoint::CreateButton::__anon039118500502(const ECheckBoxState InCheckBoxState)
```

Лямбда AST · строки 105–110

```
104 Захват лямбды — [this, InValue]
106 Если (const TSharedPtr<IPropertyHandle> Property = WeakProperty.Pin())
108   Вызывает Property->SetValue(InValue)
```

<a id="sym-846329"></a>

## SAvaStaggerOperationPoint::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/Widgets/SAvaStaggerOperationPoint.h, строка 13 · function

```
SAvaStaggerOperationPoint::SLATE_BEGIN_ARGS(SAvaStaggerOperationPoint)
```

AST · строки 13–13

```
13 Пустое тело функции.
```

<a id="sym-846330"></a>

## SAvaStaggerOperationPoint::SLATE_END_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/Widgets/SAvaStaggerOperationPoint.h, строка 14 · prototype

```
SAvaStaggerOperationPoint::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-846331"></a>

## SAvaStaggerOperationPoint::CreateButton

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/Widgets/SAvaStaggerOperationPoint.h, строка 19 · prototype

```
TSharedRef<SCheckBox> SAvaStaggerOperationPoint::CreateButton(const float InValue,const FName InImageBrushName)
```

[Разбор связанной реализации](symbols-0847.md#sym-846326)

<a id="sym-846332"></a>

## SAvaStaggerSettingsRadioGroup::DECLARE_DELEGATE_OneParam

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/Widgets/SAvaStaggerSettingsRadioGroup.h, строка 16 · prototype

```
SAvaStaggerSettingsRadioGroup::DECLARE_DELEGATE_OneParam(FEnumValueChangedDelegate,const InEnumType)
```

Явное объявление · строки 16–16

```
Объявляет одноадресный делегат. Аргументы объявления — (FEnumValueChangedDelegate,const InEnumType). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-846333"></a>

## SAvaStaggerSettingsRadioGroup::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/Widgets/SAvaStaggerSettingsRadioGroup.h, строка 18 · function

```
SAvaStaggerSettingsRadioGroup::SLATE_BEGIN_ARGS(SAvaStaggerSettingsRadioGroup)
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-846334"></a>

## SAvaStaggerSettingsRadioGroup::SLATE_EVENT

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/Widgets/SAvaStaggerSettingsRadioGroup.h, строка 19 · function

```
SAvaStaggerSettingsRadioGroup::SLATE_EVENT(FEnumValueChangedDelegate,OnValueChanged)
```

Границы Ctags · строки 19–60

```
24 Объявляет — const UEnum* const Enum = StaticEnum<InEnumType>();
25 Вызывает check(Enum)
27 Записывает в WeakProperty значение InWeakProperty
29 Записывает в OnValueChanged значение InArgs._OnValueChanged
31 Объявляет — const TSharedRef<SUniformWrapPanel> WrapPanel = SNew(SUniformWrapPanel) .HAlign(HAlign_Fill) .SlotPadding(FMargin(0.f, 0.f, 1.f, 1.f)) .NumColumnsOverride(3);
36 Цикл — for (int32 Index = 0; Index < Enum->NumEnums() - 1; ++Index)
38   Объявляет — const bool bIsHidden = Enum->HasMetaData(TEXT("Hidden"), Index);
39   Если (!bIsHidden)
41     Объявляет — const TSharedRef<SCheckBox> NewButton = CreateButton(static_cast<InEnumType>(Enum->GetValueByIndex(Index)) , Enum->GetDisplayNameTextByIndex(Index) , Enum->GetToolTipTextByIndex(Index));
44     Вызывает Buttons.Add(NewButton)
46     Операция — WrapPanel->AddSlot() .VAlign(VAlign_Center) [ NewButton ]
54 Операция — ChildSlot .HAlign(HAlign_Fill) .Padding(FMargin(0.f, 3.f)) [ WrapPanel ]
```

<a id="sym-846335"></a>

## SAvaStaggerSettingsRadioGroup::CreateButton

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/Widgets/SAvaStaggerSettingsRadioGroup.h, строка 63 · function

```
TSharedRef<SCheckBox> SAvaStaggerSettingsRadioGroup::CreateButton(const InEnumType InValue,const FText & InText,const FText & InToolTipText)
```

AST · строки 63–96

```
65 Возвращает SNew(SCheckBox) .Type(ESlateCheckBoxType::ToggleButton) .Style(&FAppStyle::Get().GetWidgetStyle<FCheckBoxStyle>(TEXT("Sequencer.Outliner.ToggleButton"))) .HAlign(HAlign_Center) .Padding(FMargin(4.f, 3.f)) .ToolTipText(InToolTipText) .IsChecked_Lambda([this, InValue]() -> ECheckBoxState { uint8 Value = 0; WeakProperty.Pin()->GetValue(Value); return InValue == static_cast<InEnumType>(Value) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this, InValue](const ECheckBoxState InCheckBoxState) { if (const TSharedPtr<IPropertyHandle> Property = WeakProperty.Pin()) { Property->SetValue(static_cast<uint8>(InValue)); } OnValueChanged.ExecuteIfBound(InValue); }) [ SNew(SBox) .WidthOverride(90.f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(InText) ] ]
```

<a id="sym-846336"></a>

## SAvaStaggerSettingsRadioGroup::CreateButton::__anon894046870102

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/Widgets/SAvaStaggerSettingsRadioGroup.h, строка 72 · function

```
ECheckBoxState SAvaStaggerSettingsRadioGroup::CreateButton::__anon894046870102()
```

Лямбда AST · строки 72–76

```
71 Захват лямбды — [this, InValue]
73 Объявляет — uint8 Value = 0;
74 Вызывает WeakProperty.Pin()->GetValue(Value)
75 Возвращает InValue == static_cast<InEnumType>(Value) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-846337"></a>

## SAvaStaggerSettingsRadioGroup::CreateButton::__anon894046870202

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/Widgets/SAvaStaggerSettingsRadioGroup.h, строка 78 · function

```
SAvaStaggerSettingsRadioGroup::CreateButton::__anon894046870202(const ECheckBoxState InCheckBoxState)
```

Лямбда AST · строки 78–84

```
77 Захват лямбды — [this, InValue]
79 Если (const TSharedPtr<IPropertyHandle> Property = WeakProperty.Pin())
81   Вызывает Property->SetValue(static_cast<uint8>(InValue))
83 Вызывает OnValueChanged.ExecuteIfBound(InValue)
```

<a id="sym-846338"></a>

## SAvaStaggerSettingsRadioGroup::GetEnumValue

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/Widgets/SAvaStaggerSettingsRadioGroup.h, строка 98 · function

```
InEnumType SAvaStaggerSettingsRadioGroup::GetEnumValue() const
```

AST · строки 98–107

```
100 Если (const TSharedPtr<IPropertyHandle> Property = WeakProperty.Pin())
102   Объявляет — uint8 Value = 0;
103   Вызывает Property->GetValue(Value)
104   Возвращает static_cast<InEnumType>(Value)
106 Возвращает InEnumType::Default
```

<a id="sym-846339"></a>

## SAvaStaggerTool::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/Widgets/SAvaStaggerTool.cpp, строка 23 · function

```
void SAvaStaggerTool::Construct(const FArguments & InArgs,const TWeakPtr<FAvaStaggerTool> & InWeakTool)
```

AST · строки 23–48

```
25 Вызывает check(InWeakTool.IsValid())
26 Записывает в WeakTool значение InWeakTool
28 Записывает в OnResetToDefaults значение InArgs._OnResetToDefaults
29 Записывает в OnSettingChange значение InArgs._OnSettingChange
30 Записывает в OnApply значение InArgs._OnApply
32 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(5.f, 5.f, 5.f, 2.f) [ ConstructApplyRow() ] + SVerticalBox::Slot() .AutoHeight() .Padding(5.f, 0.f, 5.f, 5.f) [ ConstructDetails() ] ]
```

<a id="sym-846340"></a>

## SAvaStaggerTool::ConstructDetails

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/Widgets/SAvaStaggerTool.cpp, строка 50 · function

```
TSharedRef<SWidget> SAvaStaggerTool::ConstructDetails()
```

AST · строки 50–73

```
52 Если (!WeakTool.IsValid())
54   Возвращает SNullWidget::NullWidget
57 Объявляет — FDetailsViewArgs DetailsViewArgs;
58 Записывает в DetailsViewArgs.bAllowSearch значение false
59 Записывает в DetailsViewArgs.bShowOptions значение false
60 Записывает в DetailsViewArgs.bShowScrollBar значение true
61 Записывает в DetailsViewArgs.bHideSelectionTip значение true
62 Записывает в DetailsViewArgs.NotifyHook значение this
63 Записывает в DetailsViewArgs.ColumnWidth значение 0.75f
65 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::Get().GetModuleChecked<FPropertyEditorModule>(TEXT("PropertyEditor"));
66 Записывает в DetailsView значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
67 Вызывает DetailsView->RegisterInstancedCustomPropertyLayout(UAvaSequencerStaggerSettings::StaticClass() , FOnGetDetailCustomizationInstance::CreateStatic(&FAvaStaggerToolSettingsDetailsCustomization::MakeInstance, WeakTool))
70 Вызывает DetailsView->SetObject(WeakTool.Pin()->GetSettings())
72 Возвращает DetailsView.ToSharedRef()
```

<a id="sym-846341"></a>

## SAvaStaggerTool::ConstructApplyRow

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/Widgets/SAvaStaggerTool.cpp, строка 75 · function

```
TSharedRef<SWidget> SAvaStaggerTool::ConstructApplyRow()
```

AST · строки 75–183

```
77 Объявляет — constexpr float ButtonSize = 22.f;
78 Объявляет — constexpr float ImageSize = 14.f;
79 Объявляет — constexpr float Spacing = 5.f;
81 Возвращает SNew(SBox) .HeightOverride(ButtonSize) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Fill) .Padding(Spacing, 0.f, Spacing, 0.f) [ SNew(SCheckBox) .Style(FAppStyle::Get(), TEXT("Sequencer.Outliner.ToggleButton")) .ToolTipText(LOCTEXT("AutoApplyToolTip", "Auto apply options on change")) .IsChecked_Lambda([this]() { return (WeakTool.IsValid() && WeakTool.Pin()->IsAutoApplying()) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged(this, &SAvaStaggerTool::OnToggleAutoUpdateClick) [ SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SImage) .DesiredSizeOverride(FVector2D(ImageSize)) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::GetBrush(TEXT("MaterialEditor.Apply"))) ] ] ] + SHorizontalBox::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Bottom) .Padding(Spacing, 0.f, 0.f, 0.f) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), TEXT("HintText")) .Text(this, &SAvaStaggerTool::GetSelectionText) .ToolTipText(this, &SAvaStaggerTool::GetSelectionToolTipText) .ColorAndOpacity(this, &SAvaStaggerTool::GetSelectionTextColor) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Fill) .Padding(Spacing, 0.f, 0.f, 0.f) [ SNew(SButton) .ContentPadding(2.f) .ToolTipText(FSequencerCommands::Get().AlignSelectionToPlayhead->GetDescription()) .IsEnabled(this, &SAvaStaggerTool::OnCanAlignToPlayhead) .OnClicked(this, &SAvaStaggerTool::OnAlignToPlayhead) [ SNew(SImage) .DesiredSizeOverride(FVector2D(ImageSize)) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::GetBrush(TEXT("HorizontalAlignment_Left"))) ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Fill) .Padding(Spacing, 0.f, 0.f, 0.f) [ SNew(SButton) .ContentPadding(2.f) .Text(LOCTEXT("ApplyButtonText", "Apply")) .OnClicked(this, &SAvaStaggerTool::OnApplyButtonClick) .IsEnabled_Lambda([this]() { if (const TSharedPtr<FAvaStaggerTool> Tool = WeakTool.Pin()) { return Tool->HasValidSelection() && !Tool->IsAutoApplying(); } return false; }) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Fill) .Padding(Spacing, 0.f, Spacing, 0.f) [ SNew(SBox) .WidthOverride(ButtonSize) [ SNew(SButton) .ContentPadding(2.f) .ButtonStyle(FAppStyle::Get(), TEXT("SimpleButton")) .ToolTipText(LOCTEXT("ResetToDefaultsToolTip", "Reset All to Defaults")) .OnClicked(this, &SAvaStaggerTool::OnResetToDefaultsClick) .IsEnabled_Lambda([this]() { return WeakTool.IsValid() ? WeakTool.Pin()->GetSettings()->CanResetToolOptions() : false; }) [ SNew(SImage) .DesiredSizeOverride(FVector2D(ImageSize)) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::GetBrush(TEXT("PropertyWindow.DiffersFromDefault"))) ] ] ] ]
```

<a id="sym-846342"></a>

## SAvaStaggerTool::ConstructApplyRow::__anon0dc1e1730102

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/Widgets/SAvaStaggerTool.cpp, строка 94 · function

```
SAvaStaggerTool::ConstructApplyRow::__anon0dc1e1730102()
```

Лямбда AST · строки 94–97

```
93 Захват лямбды — [this]
95 Возвращает (WeakTool.IsValid() && WeakTool.Pin()->IsAutoApplying()) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-846343"></a>

## SAvaStaggerTool::ConstructApplyRow::__anon0dc1e1730202

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/Widgets/SAvaStaggerTool.cpp, строка 149 · function

```
SAvaStaggerTool::ConstructApplyRow::__anon0dc1e1730202()
```

Лямбда AST · строки 149–155

```
148 Захват лямбды — [this]
150 Если (const TSharedPtr<FAvaStaggerTool> Tool = WeakTool.Pin())
152   Возвращает Tool->HasValidSelection() && !Tool->IsAutoApplying()
154 Возвращает false
```

<a id="sym-846344"></a>

## SAvaStaggerTool::ConstructApplyRow::__anon0dc1e1730302

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/Widgets/SAvaStaggerTool.cpp, строка 171 · function

```
SAvaStaggerTool::ConstructApplyRow::__anon0dc1e1730302()
```

Лямбда AST · строки 171–173

```
170 Захват лямбды — [this]
172 Возвращает WeakTool.IsValid() ? WeakTool.Pin()->GetSettings()->CanResetToolOptions() : false
```

<a id="sym-846345"></a>

## SAvaStaggerTool::GetSelectionText

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/Widgets/SAvaStaggerTool.cpp, строка 185 · function

```
FText SAvaStaggerTool::GetSelectionText() const
```

AST · строки 185–206

```
187 Объявляет — const TSharedPtr<FAvaStaggerTool> StaggerTool = WeakTool.Pin();
188 Если (!StaggerTool.IsValid())
190   Возвращает FText::GetEmpty()
193 Если (StaggerTool->IsBarSelection())
195   Объявляет — const FText SelectionCountText = FText::FromString(FString::FromInt(StaggerTool->GetSelectionCount()));
196   Возвращает FText::Format(LOCTEXT("LayerBarSelectionDetails", "{0} Layer Bars Selected"), SelectionCountText)
199 Если (StaggerTool->IsKeySelection())
201   Объявляет — const FText SelectionCountText = FText::FromString(FString::FromInt(StaggerTool->GetSelectionCount()));
202   Возвращает FText::Format(LOCTEXT("KeyFrameSelectionDetails", "{0} Key Frames Selected"), SelectionCountText)
205 Возвращает LOCTEXT("InvalidSelection", "Invalid Selection")
```

<a id="sym-846346"></a>

## SAvaStaggerTool::GetSelectionToolTipText

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/Widgets/SAvaStaggerTool.cpp, строка 208 · function

```
FText SAvaStaggerTool::GetSelectionToolTipText() const
```

Возвращает результат LOCTEXT с аргументами "InvalidSelectionTooltip", "Select at least two Sequencer outliner tracks containing a layer bar or at least two layer bars directly\n\n" " - OR -\n\n" "Select at least two Sequencer key frames\n\n" "*NOTE* Order of selection matters! Tracks will be staggered in the order they were selected". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 208–215

```
210 Возвращает LOCTEXT("InvalidSelectionTooltip", "Select at least two Sequencer outliner tracks containing a layer bar or at least two layer bars directly\n\n" " - OR -\n\n" "Select at least two Sequencer key frames\n\n" "*NOTE* Order of selection matters! Tracks will be staggered in the order they were selected")
```

<a id="sym-846347"></a>

## SAvaStaggerTool::GetSelectionTextColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/Widgets/SAvaStaggerTool.cpp, строка 217 · function

```
FSlateColor SAvaStaggerTool::GetSelectionTextColor() const
```

AST · строки 217–220

```
219 Возвращает (WeakTool.IsValid() && WeakTool.Pin()->HasValidSelection()) ? GetForegroundColor() : FStyleColors::Error
```

<a id="sym-846348"></a>

## SAvaStaggerTool::OnApplyButtonClick

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/Widgets/SAvaStaggerTool.cpp, строка 222 · function

```
FReply SAvaStaggerTool::OnApplyButtonClick()
```

AST · строки 222–227

```
224 Вызывает OnApply.ExecuteIfBound()
226 Возвращает FReply::Handled()
```

<a id="sym-846349"></a>

## SAvaStaggerTool::OnResetToDefaultsClick

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/Widgets/SAvaStaggerTool.cpp, строка 229 · function

```
FReply SAvaStaggerTool::OnResetToDefaultsClick()
```

AST · строки 229–234

```
231 Вызывает OnResetToDefaults.ExecuteIfBound()
233 Возвращает FReply::Handled()
```

<a id="sym-846350"></a>

## SAvaStaggerTool::OnToggleAutoUpdateClick

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/Widgets/SAvaStaggerTool.cpp, строка 236 · function

```
void SAvaStaggerTool::OnToggleAutoUpdateClick(const ECheckBoxState InNewState)
```

AST · строки 236–251

```
238 Если (!WeakTool.IsValid())
240   Завершает вызов без значения
243 Объявляет — UAvaSequencerStaggerSettings* const Settings = WeakTool.Pin()->GetSettings();
245 Записывает в Settings->bAutoApply значение InNewState == ECheckBoxState::Checked
247 Если (Settings->bAutoApply)
249   Вызывает OnApply.ExecuteIfBound()
```

<a id="sym-846351"></a>

## SAvaStaggerTool::OnCanAlignToPlayhead

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/Widgets/SAvaStaggerTool.cpp, строка 253 · function

```
bool SAvaStaggerTool::OnCanAlignToPlayhead() const
```

AST · строки 253–260

```
255 Если (const TSharedPtr<FAvaStaggerTool> Tool = WeakTool.Pin())
257   Возвращает Tool->CanAlignToPlayhead()
259 Возвращает false
```

<a id="sym-846352"></a>

## SAvaStaggerTool::OnAlignToPlayhead

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/Widgets/SAvaStaggerTool.cpp, строка 262 · function

```
FReply SAvaStaggerTool::OnAlignToPlayhead()
```

AST · строки 262–269

```
264 Если (const TSharedPtr<FAvaStaggerTool> Tool = WeakTool.Pin())
266   Вызывает Tool->AlignToPlayhead()
268 Возвращает FReply::Handled()
```

<a id="sym-846353"></a>

## SAvaStaggerTool::NotifyPostChange

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/Widgets/SAvaStaggerTool.cpp, строка 271 · function

```
void SAvaStaggerTool::NotifyPostChange(const FPropertyChangedEvent & InPropertyChangedEvent,FProperty * const InPropertyChanged)
```

AST · строки 271–274

```
273 Вызывает OnSettingChange.ExecuteIfBound(InPropertyChanged->GetFName())
```

<a id="sym-846354"></a>

## SAvaStaggerTool::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/Widgets/SAvaStaggerTool.h, строка 22 · function

```
SAvaStaggerTool::SLATE_BEGIN_ARGS(SAvaStaggerTool)
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-846355"></a>

## SAvaStaggerTool::SLATE_EVENT

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/Widgets/SAvaStaggerTool.h, строка 23 · prototype

```
SAvaStaggerTool::SLATE_EVENT(FSimpleDelegate,OnResetToDefaults)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-846356"></a>

## SAvaStaggerTool::ConstructDetails

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/Widgets/SAvaStaggerTool.h, строка 31 · prototype

```
TSharedRef<SWidget> SAvaStaggerTool::ConstructDetails()
```

[Разбор связанной реализации](symbols-0847.md#sym-846340)

<a id="sym-846357"></a>

## SAvaStaggerTool::ConstructApplyRow

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/Widgets/SAvaStaggerTool.h, строка 32 · prototype

```
TSharedRef<SWidget> SAvaStaggerTool::ConstructApplyRow()
```

[Разбор связанной реализации](symbols-0847.md#sym-846341)

<a id="sym-846358"></a>

## SAvaStaggerTool::GetSelectionText

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/Widgets/SAvaStaggerTool.h, строка 34 · prototype

```
FText SAvaStaggerTool::GetSelectionText() const
```

[Разбор связанной реализации](symbols-0847.md#sym-846345)

<a id="sym-846359"></a>

## SAvaStaggerTool::GetSelectionToolTipText

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/Widgets/SAvaStaggerTool.h, строка 35 · prototype

```
FText SAvaStaggerTool::GetSelectionToolTipText() const
```

[Разбор связанной реализации](symbols-0847.md#sym-846346)

<a id="sym-846360"></a>

## SAvaStaggerTool::GetSelectionTextColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/Widgets/SAvaStaggerTool.h, строка 36 · prototype

```
FSlateColor SAvaStaggerTool::GetSelectionTextColor() const
```

[Разбор связанной реализации](symbols-0847.md#sym-846347)

<a id="sym-846361"></a>

## SAvaStaggerTool::OnApplyButtonClick

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/Widgets/SAvaStaggerTool.h, строка 38 · prototype

```
FReply SAvaStaggerTool::OnApplyButtonClick()
```

[Разбор связанной реализации](symbols-0847.md#sym-846348)

<a id="sym-846362"></a>

## SAvaStaggerTool::OnResetToDefaultsClick

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/Widgets/SAvaStaggerTool.h, строка 39 · prototype

```
FReply SAvaStaggerTool::OnResetToDefaultsClick()
```

[Разбор связанной реализации](symbols-0847.md#sym-846349)

<a id="sym-846363"></a>

## SAvaStaggerTool::OnToggleAutoUpdateClick

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/Widgets/SAvaStaggerTool.h, строка 40 · prototype

```
void SAvaStaggerTool::OnToggleAutoUpdateClick(const ECheckBoxState InNewState)
```

[Разбор связанной реализации](symbols-0847.md#sym-846350)

<a id="sym-846364"></a>

## SAvaStaggerTool::OnCanAlignToPlayhead

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/Widgets/SAvaStaggerTool.h, строка 42 · prototype

```
bool SAvaStaggerTool::OnCanAlignToPlayhead() const
```

[Разбор связанной реализации](symbols-0847.md#sym-846351)

<a id="sym-846365"></a>

## SAvaStaggerTool::OnAlignToPlayhead

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/Widgets/SAvaStaggerTool.h, строка 43 · prototype

```
FReply SAvaStaggerTool::OnAlignToPlayhead()
```

[Разбор связанной реализации](symbols-0847.md#sym-846352)

<a id="sym-846366"></a>

## SAvaStaggerTool::NotifyPostChange

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Private/StaggerTool/Widgets/SAvaStaggerTool.h, строка 46 · prototype

```
void SAvaStaggerTool::NotifyPostChange(const FPropertyChangedEvent & InPropertyChangedEvent,FProperty * const InPropertyChanged)
```

[Разбор связанной реализации](symbols-0847.md#sym-846353)

Комментарий исходника

```
~ Begin FNotifyHook
```

<a id="sym-846367"></a>

## FAvaSequenceDefaultTags::FAvaSequenceDefaultTags

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Public/AvaSequenceDefaultTags.h, строка 9 · prototype

```
FAvaSequenceDefaultTags::FAvaSequenceDefaultTags()
```

[Разбор связанной реализации](symbols-0846.md#sym-845477)

<a id="sym-846368"></a>

## FAvaSequenceDefaultTags::Get

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Public/AvaSequenceDefaultTags.h, строка 12 · prototype

```
const FAvaSequenceDefaultTags & FAvaSequenceDefaultTags::Get()
```

[Разбор связанной реализации](symbols-0846.md#sym-845476)

<a id="sym-846369"></a>

## UAvaSequencerSubsystem::GetOrCreateSequencer

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Public/AvaSequencerSubsystem.h, строка 27 · prototype

```
TSharedRef<IAvaSequencer> UAvaSequencerSubsystem::GetOrCreateSequencer(IAvaSequencerProvider & InProvider,FAvaSequencerArgs && InArgs)
```

[Разбор связанной реализации](symbols-0846.md#sym-845721)

Комментарий исходника

```
Gets or Instantiates the World's Sequencer
@param InProvider the sequencer provider
@param InArgs extra arguments to dictate how the ava sequencer is instantiated
@returns an existing or new valid IAvaSequencer instance
@note the subsystem holds a non-owning reference of the sequencer, the provider is what ideally should be holding the owning reference
```

<a id="sym-846370"></a>

## UAvaSequencerSubsystem::GetSequencer

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Public/AvaSequencerSubsystem.h, строка 29 · function

```
TSharedPtr<IAvaSequencer> UAvaSequencerSubsystem::GetSequencer() const
```

Возвращает результат SequencerWeak.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает SequencerWeak.Pin()
```

<a id="sym-846371"></a>

## UAvaSequencerSubsystem::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Public/AvaSequencerSubsystem.h, строка 32 · prototype

```
UAvaSequencerSubsystem::DECLARE_MULTICAST_DELEGATE_OneParam(FOnAvaSequencerCreated,TSharedRef<IAvaSequencer>)
```

Явное объявление · строки 32–32

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAvaSequencerCreated,TSharedRef<IAvaSequencer>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-846372"></a>

## UAvaSequencerSubsystem::OnSequencerCreated

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Public/AvaSequencerSubsystem.h, строка 33 · function

```
FOnAvaSequencerCreated & UAvaSequencerSubsystem::OnSequencerCreated()
```

Границы Ctags · строки 33–33

```
33 Возвращает OnSequencerCreatedDelegate
```

<a id="sym-846373"></a>

## UAvaSequencerSubsystem::DoesSupportWorldType

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Public/AvaSequencerSubsystem.h, строка 36 · prototype

```
bool UAvaSequencerSubsystem::DoesSupportWorldType(const EWorldType::Type InWorldType) const
```

[Разбор связанной реализации](symbols-0846.md#sym-845722)

Комментарий исходника

```
~ Begin UWorldSubsystem
```

<a id="sym-846374"></a>

## FAvaSequencerUtils::GetSequencerModuleName

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Public/AvaSequencerUtils.h, строка 21 · function

```
const FName & FAvaSequencerUtils::GetSequencerModuleName()
```

Границы Ctags · строки 21–25

```
23 Объявляет — static const FName SequencerModuleName("Sequencer");
24 Возвращает SequencerModuleName
```

<a id="sym-846375"></a>

## FAvaSequencerUtils::GetSequencerModule

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Public/AvaSequencerUtils.h, строка 27 · function

```
ISequencerModule & FAvaSequencerUtils::GetSequencerModule()
```

Границы Ctags · строки 27–30

```
29 Возвращает FModuleManager::Get().LoadModuleChecked<ISequencerModule>(GetSequencerModuleName())
```

<a id="sym-846376"></a>

## FAvaSequencerUtils::IsSequencerModuleLoaded

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Public/AvaSequencerUtils.h, строка 32 · function

```
bool FAvaSequencerUtils::IsSequencerModuleLoaded()
```

AST · строки 32–35

```
34 Возвращает FModuleManager::Get().IsModuleLoaded(GetSequencerModuleName())
```

<a id="sym-846377"></a>

## FAvaSequencerUtils::CreateSequencerController

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Public/AvaSequencerUtils.h, строка 37 · prototype

```
TSharedRef<IAvaSequencerController> FAvaSequencerUtils::CreateSequencerController()
```

[Разбор связанной реализации](symbols-0846.md#sym-845723)

<a id="sym-846378"></a>

## FAvaSequencerUtils::GetSequencerWorld

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Public/AvaSequencerUtils.h, строка 40 · prototype

```
UWorld * FAvaSequencerUtils::GetSequencerWorld(const TSharedRef<ISequencer> & InSequencer)
```

[Разбор связанной реализации](symbols-0846.md#sym-845724)

Комментарий исходника

```
@return Motion Design Sequencer World from an ISequencer
```

<a id="sym-846379"></a>

## FAvaSequencerUtils::GetSequencerSubsystem

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Public/AvaSequencerUtils.h, строка 43 · prototype

```
UAvaSequencerSubsystem * FAvaSequencerUtils::GetSequencerSubsystem(const TSharedRef<ISequencer> & InSequencer)
```

[Разбор связанной реализации](symbols-0846.md#sym-845725)

Комментарий исходника

```
@return Motion Design Sequencer Subsystem from an ISequencer
```

<a id="sym-846380"></a>

## FAvaSequencerUtils::GetSceneSubsystem

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Public/AvaSequencerUtils.h, строка 46 · prototype

```
UAvaSceneSubsystem * FAvaSequencerUtils::GetSceneSubsystem(const TSharedRef<ISequencer> & InSequencer)
```

[Разбор связанной реализации](symbols-0846.md#sym-845726)

Комментарий исходника

```
@return Motion Design Scene Subsystem from an ISequencer
```

<a id="sym-846381"></a>

## FAvaSequencerUtils::GetSceneInterface

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Public/AvaSequencerUtils.h, строка 49 · prototype

```
IAvaSceneInterface * FAvaSequencerUtils::GetSceneInterface(const TSharedRef<ISequencer> & InSequencer)
```

[Разбор связанной реализации](symbols-0846.md#sym-845727)

Комментарий исходника

```
@return Motion Design Scene Interface from an ISequencer
```

<a id="sym-846382"></a>

## FAvaSequencerUtils::GetSequenceProvider

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Public/AvaSequencerUtils.h, строка 52 · prototype

```
IAvaSequenceProvider * FAvaSequencerUtils::GetSequenceProvider(const TSharedRef<ISequencer> & InSequencer)
```

[Разбор связанной реализации](symbols-0846.md#sym-845728)

Комментарий исходника

```
@return Motion Design Sequence Provider from an ISequencer
```

<a id="sym-846383"></a>

## FAvaSequencerUtils::GetAvaSequencer

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Public/AvaSequencerUtils.h, строка 55 · prototype

```
TSharedPtr<IAvaSequencer> FAvaSequencerUtils::GetAvaSequencer(const TSharedRef<ISequencer> & InSequencer)
```

[Разбор связанной реализации](symbols-0846.md#sym-845729)

Комментарий исходника

```
@return Motion Design Sequencer from an ISequencer
```

<a id="sym-846384"></a>

## IAvaSequencer::~IAvaSequencer

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Public/IAvaSequencer.h, строка 29 · prototype

```
IAvaSequencer::~IAvaSequencer()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-846385"></a>

## IAvaSequencer::GetProvider

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Public/IAvaSequencer.h, строка 31 · prototype

```
const IAvaSequencerProvider & IAvaSequencer::GetProvider() const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-846386"></a>

## IAvaSequencer::GetSequencer

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Public/IAvaSequencer.h, строка 34 · function

```
TSharedRef<ISequencer> IAvaSequencer::GetSequencer() const
```

AST · строки 34–37

```
36 Возвращает GetSequencerPtr().ToSharedRef()
```

<a id="sym-846387"></a>

## IAvaSequencer::GetSequencerPtr

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Public/IAvaSequencer.h, строка 40 · prototype

```
TSharedPtr<ISequencer> IAvaSequencer::GetSequencerPtr() const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-846388"></a>

## IAvaSequencer::GetSequencerSettings

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Public/IAvaSequencer.h, строка 42 · prototype

```
USequencerSettings * IAvaSequencer::GetSequencerSettings() const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-846389"></a>

## IAvaSequencer::SetBaseCommandList

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Public/IAvaSequencer.h, строка 45 · prototype

```
void IAvaSequencer::SetBaseCommandList(const TSharedPtr<FUICommandList> & InBaseCommandList)
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-846390"></a>

## IAvaSequencer::GetViewedSequence

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Public/IAvaSequencer.h, строка 48 · prototype

```
UAvaSequence * IAvaSequencer::GetViewedSequence() const
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-846391"></a>

## IAvaSequencer::GetDefaultSequence

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Public/IAvaSequencer.h, строка 51 · prototype

```
UAvaSequence * IAvaSequencer::GetDefaultSequence() const
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-846392"></a>

## IAvaSequencer::SetViewedSequence

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Public/IAvaSequencer.h, строка 54 · prototype

```
void IAvaSequencer::SetViewedSequence(UAvaSequence * InSequenceToView)
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-846393"></a>

## IAvaSequencer::GetSequencesForObject

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Public/IAvaSequencer.h, строка 57 · prototype

```
TArray<UAvaSequence * > IAvaSequencer::GetSequencesForObject(UObject * InObject) const
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-846394"></a>

## IAvaSequencer::CreateSequenceWidget

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Public/IAvaSequencer.h, строка 59 · prototype

```
TSharedRef<SWidget> IAvaSequencer::CreateSequenceWidget()
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-846395"></a>

## IAvaSequencer::OnActorsCopied

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Public/IAvaSequencer.h, строка 62 · prototype

```
void IAvaSequencer::OnActorsCopied(FString & InOutCopiedData,TConstArrayView<AActor * > InCopiedActors)
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-846396"></a>

## IAvaSequencer::OnActorsPasted

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Public/IAvaSequencer.h, строка 65 · prototype

```
void IAvaSequencer::OnActorsPasted(FStringView InPastedData,const TMap<FName,AActor * > & InPastedActors)
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-846397"></a>

## IAvaSequencer::OnEditorSelectionChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Public/IAvaSequencer.h, строка 68 · prototype

```
void IAvaSequencer::OnEditorSelectionChanged(const FAvaEditorSelection & InEditorSelection)
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-846398"></a>

## IAvaSequencer::NotifyOnSequenceTreeChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Public/IAvaSequencer.h, строка 71 · prototype

```
void IAvaSequencer::NotifyOnSequenceTreeChanged()
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-846399"></a>

## IAvaSequencer::GetRootSequences

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Public/IAvaSequencer.h, строка 74 · prototype

```
const TArray<TWeakObjectPtr<UAvaSequence>> & IAvaSequencer::GetRootSequences() const
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-846400"></a>

## IAvaSequencer::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Public/IAvaSequencer.h, строка 76 · prototype

```
IAvaSequencer::DECLARE_MULTICAST_DELEGATE_OneParam(FOnSequenceAdded,UAvaSequence *)
```

Явное объявление · строки 76–76

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSequenceAdded,UAvaSequence *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-846401"></a>

## IAvaSequencer::OnSequenceAdded

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Public/IAvaSequencer.h, строка 77 · prototype

```
FOnSequenceAdded & IAvaSequencer::OnSequenceAdded()
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-846402"></a>

## IAvaSequencer::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Public/IAvaSequencer.h, строка 79 · prototype

```
IAvaSequencer::DECLARE_MULTICAST_DELEGATE_OneParam(FOnSequenceRemoved,UAvaSequence *)
```

Явное объявление · строки 79–79

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSequenceRemoved,UAvaSequence *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-846403"></a>

## IAvaSequencer::OnSequenceRemoved

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Public/IAvaSequencer.h, строка 80 · prototype

```
FOnSequenceRemoved & IAvaSequencer::OnSequenceRemoved()
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-846404"></a>

## IAvaSequencer::CanAddSequence

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Public/IAvaSequencer.h, строка 82 · prototype

```
bool IAvaSequencer::CanAddSequence() const
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-846405"></a>

## IAvaSequencer::AddSequence

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Public/IAvaSequencer.h, строка 83 · prototype

```
UAvaSequence * IAvaSequencer::AddSequence(UAvaSequence * const InParentSequence=nullptr)
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-846406"></a>

## IAvaSequencer::AddSequenceFromPresets

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Public/IAvaSequencer.h, строка 86 · prototype

```
uint32 IAvaSequencer::AddSequenceFromPresets(TConstArrayView<const FAvaSequencePreset * > InPresets)
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-846407"></a>

## IAvaSequencer::DeleteSequences

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Public/IAvaSequencer.h, строка 88 · prototype

```
void IAvaSequencer::DeleteSequences(const TSet<UAvaSequence * > & InSequences)
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-846408"></a>

## IAvaSequencerController::~IAvaSequencerController

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Public/IAvaSequencerController.h, строка 12 · prototype

```
IAvaSequencerController::~IAvaSequencerController()
```

Явное объявление · строки 12–12

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-846409"></a>

## IAvaSequencerController::SetSequencer

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Public/IAvaSequencerController.h, строка 14 · prototype

```
void IAvaSequencerController::SetSequencer(const TSharedPtr<ISequencer> & InSequencer)
```

Явное объявление · строки 14–14

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-846410"></a>

## IAvaSequencerProvider::~IAvaSequencerProvider

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Public/IAvaSequencerProvider.h, строка 24 · prototype

```
IAvaSequencerProvider::~IAvaSequencerProvider()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-846411"></a>

## IAvaSequencerProvider::GetAvaSequencer

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Public/IAvaSequencerProvider.h, строка 26 · prototype

```
TSharedPtr<IAvaSequencer> IAvaSequencerProvider::GetAvaSequencer() const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-846412"></a>

## IAvaSequencerProvider::GetExternalSequencer

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Public/IAvaSequencerProvider.h, строка 29 · function

```
TSharedPtr<ISequencer> IAvaSequencerProvider::GetExternalSequencer() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 29–29

```
29 Возвращает nullptr
```

<a id="sym-846413"></a>

## IAvaSequencerProvider::OnViewedSequenceChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Public/IAvaSequencerProvider.h, строка 31 · function

```
void IAvaSequencerProvider::OnViewedSequenceChanged(UAvaSequence * InOldSequence,UAvaSequence * InNewSequence)
```

AST · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-846414"></a>

## IAvaSequencerProvider::GetSequenceProvider

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Public/IAvaSequencerProvider.h, строка 34 · prototype

```
IAvaSequenceProvider * IAvaSequencerProvider::GetSequenceProvider() const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-846415"></a>

## IAvaSequencerProvider::GetSequencerModeTools

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Public/IAvaSequencerProvider.h, строка 37 · prototype

```
FEditorModeTools * IAvaSequencerProvider::GetSequencerModeTools() const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-846416"></a>

## IAvaSequencerProvider::GetPlaybackObject

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Public/IAvaSequencerProvider.h, строка 39 · prototype

```
IAvaSequencePlaybackObject * IAvaSequencerProvider::GetPlaybackObject() const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-846417"></a>

## IAvaSequencerProvider::GetSequencerToolkitHost

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Public/IAvaSequencerProvider.h, строка 42 · prototype

```
TSharedPtr<IToolkitHost> IAvaSequencerProvider::GetSequencerToolkitHost() const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-846418"></a>

## IAvaSequencerProvider::GetPlaybackContext

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Public/IAvaSequencerProvider.h, строка 45 · prototype

```
UObject * IAvaSequencerProvider::GetPlaybackContext() const
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-846419"></a>

## IAvaSequencerProvider::CanEditOrPlaySequences

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Public/IAvaSequencerProvider.h, строка 48 · prototype

```
bool IAvaSequencerProvider::CanEditOrPlaySequences() const
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-846420"></a>

## IAvaSequencerProvider::GetCustomCleanViewViewportClients

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Public/IAvaSequencerProvider.h, строка 51 · function

```
void IAvaSequencerProvider::GetCustomCleanViewViewportClients(TArray<TWeakPtr<FEditorViewportClient>> & OutViewportClients) const
```

AST · строки 51–51

```
51 Пустое тело функции.
```

<a id="sym-846421"></a>

## IAvaSequencerProvider::OnUpdateCameraCut

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Public/IAvaSequencerProvider.h, строка 54 · function

```
void IAvaSequencerProvider::OnUpdateCameraCut(UObject * InCameraObject,bool bInJumpCut)
```

Границы Ctags · строки 54–54

```
54 Пустое тело функции.
```

<a id="sym-846422"></a>

## IAvaSequencerProvider::ExportSequences

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Public/IAvaSequencerProvider.h, строка 57 · function

```
void IAvaSequencerProvider::ExportSequences(TConstArrayView<UAvaSequence * > InSequencesToExport)
```

AST · строки 57–57

```
57 Пустое тело функции.
```

<a id="sym-846423"></a>

## FAvaSequencePreset::FAvaSequencePreset

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Public/Settings/AvaSequencePreset.h, строка 19 · prototype

```
FAvaSequencePreset::FAvaSequencePreset()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-846424"></a>

## FAvaSequencePreset::~FAvaSequencePreset

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Public/Settings/AvaSequencePreset.h, строка 20 · prototype

```
FAvaSequencePreset::~FAvaSequencePreset()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-846425"></a>

## FAvaSequencePreset::FAvaSequencePreset

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Public/Settings/AvaSequencePreset.h, строка 22 · function

```
FAvaSequencePreset::FAvaSequencePreset(FName InPresetName)
```

Границы Ctags · строки 22–25

```
24 Пустое тело функции.
```

<a id="sym-846426"></a>

## FAvaSequencePreset::ShouldModifySequence

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Public/Settings/AvaSequencePreset.h, строка 27 · prototype

```
bool FAvaSequencePreset::ShouldModifySequence() const
```

[Разбор связанной реализации](symbols-0847.md#sym-846157)

<a id="sym-846427"></a>

## FAvaSequencePreset::ShouldModifyMovieScene

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Public/Settings/AvaSequencePreset.h, строка 29 · prototype

```
bool FAvaSequencePreset::ShouldModifyMovieScene() const
```

[Разбор связанной реализации](symbols-0847.md#sym-846158)

<a id="sym-846428"></a>

## FAvaSequencePreset::ApplyPreset

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Public/Settings/AvaSequencePreset.h, строка 31 · prototype

```
void FAvaSequencePreset::ApplyPreset(UAvaSequence * InSequence) const
```

[Разбор связанной реализации](symbols-0847.md#sym-846159)

<a id="sym-846429"></a>

## FAvaSequencePreset::operator ==

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Public/Settings/AvaSequencePreset.h, строка 33 · function

```
bool FAvaSequencePreset::operator ==(const FAvaSequencePreset & InOther) const
```

Результат определяет оператор == для левого операнда PresetName и правого операнда InOther.PresetName.

AST · строки 33–36

```
35 Возвращает PresetName == InOther.PresetName
```

<a id="sym-846430"></a>

## FAvaSequencePreset::operator ==

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Public/Settings/AvaSequencePreset.h, строка 38 · function

```
bool FAvaSequencePreset::operator ==(const FAvaSequencePreset::FKeyType & InKey) const
```

Результат определяет оператор == для левого операнда PresetName и правого операнда InKey.

AST · строки 38–41

```
40 Возвращает PresetName == InKey
```

<a id="sym-846431"></a>

## GetTypeHash

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Public/Settings/AvaSequencePreset.h, строка 43 · function

```
uint32 GetTypeHash(const FAvaSequencePreset & InPreset)
```

Возвращает результат GetTypeHash с аргументами InPreset.PresetName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает GetTypeHash(InPreset.PresetName)
```

<a id="sym-846432"></a>

## FAvaSequencePresetGroup::operator ==

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Public/Settings/AvaSequencePreset.h, строка 87 · function

```
bool FAvaSequencePresetGroup::operator ==(const FAvaSequencePresetGroup & InOther) const
```

Результат определяет оператор == для левого операнда GroupName и правого операнда InOther.GroupName.

AST · строки 87–90

```
89 Возвращает GroupName == InOther.GroupName
```

<a id="sym-846433"></a>

## FAvaSequencePresetGroup::operator ==

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Public/Settings/AvaSequencePreset.h, строка 92 · function

```
bool FAvaSequencePresetGroup::operator ==(const FAvaSequencePreset::FKeyType & InKey) const
```

Результат определяет оператор == для левого операнда GroupName и правого операнда InKey.

AST · строки 92–95

```
94 Возвращает GroupName == InKey
```

<a id="sym-846434"></a>

## GetTypeHash

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Public/Settings/AvaSequencePreset.h, строка 97 · function

```
uint32 GetTypeHash(const FAvaSequencePresetGroup & InPresetGroup)
```

Возвращает результат GetTypeHash с аргументами InPresetGroup.GroupName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–100

```
99 Возвращает GetTypeHash(InPresetGroup.GroupName)
```

<a id="sym-846435"></a>

## UAvaSequencerSettings::UAvaSequencerSettings

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Public/Settings/AvaSequencerSettings.h, строка 31 · prototype

```
UAvaSequencerSettings::UAvaSequencerSettings()
```

[Разбор связанной реализации](symbols-0847.md#sym-846164)

<a id="sym-846436"></a>

## UAvaSequencerSettings::GetDisplayRate

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Public/Settings/AvaSequencerSettings.h, строка 33 · function

```
FFrameRate UAvaSequencerSettings::GetDisplayRate() const
```

AST · строки 33–36

```
35 Возвращает DisplayRate.FrameRate
```

<a id="sym-846437"></a>

## UAvaSequencerSettings::GetStartTime

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Public/Settings/AvaSequencerSettings.h, строка 38 · function

```
double UAvaSequencerSettings::GetStartTime() const
```

AST · строки 38–41

```
40 Возвращает StartTime
```

<a id="sym-846438"></a>

## UAvaSequencerSettings::GetEndTime

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Public/Settings/AvaSequencerSettings.h, строка 43 · function

```
double UAvaSequencerSettings::GetEndTime() const
```

AST · строки 43–46

```
45 Возвращает EndTime
```

<a id="sym-846439"></a>

## UAvaSequencerSettings::FindPreset

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Public/Settings/AvaSequencerSettings.h, строка 49 · prototype

```
const FAvaSequencePreset * UAvaSequencerSettings::FindPreset(FName InPresetName) const
```

[Разбор связанной реализации](symbols-0847.md#sym-846165)

Комментарий исходника

```
Attempts to find the preset with the given preset name, first searching in the custom presets, then looking at the default presets
```

<a id="sym-846440"></a>

## UAvaSequencerSettings::FindPresetGroup

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Public/Settings/AvaSequencerSettings.h, строка 52 · prototype

```
const FAvaSequencePresetGroup * UAvaSequencerSettings::FindPresetGroup(FName InGroupName) const
```

[Разбор связанной реализации](symbols-0847.md#sym-846166)

Комментарий исходника

```
Attempts to find the preset group with the given preset name, first searching in the custom groups, then looking at the default (TL) groups
```

<a id="sym-846441"></a>

## UAvaSequencerSettings::GatherPresetsFromGroup

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Public/Settings/AvaSequencerSettings.h, строка 55 · prototype

```
UE_API TArray<const FAvaSequencePreset * > UAvaSequencerSettings::GatherPresetsFromGroup(FName InGroupName) const
```

[Разбор связанной реализации](symbols-0847.md#sym-846167)

Комментарий исходника

```
Finds all the presets within a preset group
```

<a id="sym-846442"></a>

## UAvaSequencerSettings::GetDefaultSequencePresets

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Public/Settings/AvaSequencerSettings.h, строка 57 · prototype

```
UE_API TConstArrayView<FAvaSequencePreset> UAvaSequencerSettings::GetDefaultSequencePresets() const
```

[Разбор связанной реализации](symbols-0847.md#sym-846168)

<a id="sym-846443"></a>

## UAvaSequencerSettings::GetTransitionLogicPresetGroups

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Public/Settings/AvaSequencerSettings.h, строка 59 · prototype

```
UE_API TConstArrayView<FAvaSequencePresetGroup> UAvaSequencerSettings::GetTransitionLogicPresetGroups() const
```

[Разбор связанной реализации](symbols-0847.md#sym-846169)

<a id="sym-846444"></a>

## UAvaSequencerSettings::GetCustomSequencePresets

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Public/Settings/AvaSequencerSettings.h, строка 61 · function

```
const TSet<FAvaSequencePreset> & UAvaSequencerSettings::GetCustomSequencePresets() const
```

Границы Ctags · строки 61–64

```
63 Возвращает CustomSequencePresets
```

<a id="sym-846445"></a>

## UAvaSequencerSettings::GetCustomPresetGroups

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Public/Settings/AvaSequencerSettings.h, строка 66 · function

```
const TSet<FAvaSequencePresetGroup> & UAvaSequencerSettings::GetCustomPresetGroups() const
```

Границы Ctags · строки 66–69

```
68 Возвращает CustomPresetGroups
```

<a id="sym-846446"></a>

## UAvaSequencerSettings::GetSidebarState

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Public/Settings/AvaSequencerSettings.h, строка 72 · function

```
FSidebarState & UAvaSequencerSettings::GetSidebarState()
```

Границы Ctags · строки 72–75

```
74 Возвращает SidebarState_DEPRECATED
```

<a id="sym-846447"></a>

## UAvaSequencerSettings::SetSidebarState

Plugins/VirtualProduction/Avalanche/Source/AvalancheSequencer/Public/Settings/AvaSequencerSettings.h, строка 78 · function

```
void UAvaSequencerSettings::SetSidebarState(const FSidebarState & InSidebarState)
```

Выполняет присваивание SidebarState_DEPRECATED из InSidebarState. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 78–81

```
80 Записывает в SidebarState_DEPRECATED значение InSidebarState
```

<a id="sym-846448"></a>

## AAvaShapeActor::AAvaShapeActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/AvaShapeActor.cpp, строка 13 · function

```
AAvaShapeActor::AAvaShapeActor()
```

AST · строки 13–32

```
15 Вызывает SetCanBeDamaged(false)
16 Записывает в PrimaryActorTick.bCanEverTick значение false
17 Записывает в PrimaryActorTick.bStartWithTickEnabled значение false
18 Записывает в PrimaryActorTick.bTickEvenWhenPaused значение false
20 Записывает в ShapeMeshComponent значение CreateDefaultSubobject<UDynamicMeshComponent>(ShapeComponentName)
23 Вызывает ShapeMeshComponent->SetCollisionProfileName(UCollisionProfile::BlockAllDynamic_ProfileName)
24 Вызывает ShapeMeshComponent->SetGenerateOverlapEvents(true)
25 Вызывает ShapeMeshComponent->SetCanEverAffectNavigation(false)
26 Вызывает ShapeMeshComponent->SetComplexAsSimpleCollisionEnabled(true)
27 Вызывает ShapeMeshComponent->SetMeshDrawPath(EDynamicMeshDrawPath::StaticDraw)
29 Вызывает SetRootComponent(ShapeMeshComponent)
31 Записывает в bFinishedCreation значение false
```

<a id="sym-846449"></a>

## AAvaShapeActor::SetDynamicMesh

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/AvaShapeActor.cpp, строка 34 · function

```
void AAvaShapeActor::SetDynamicMesh(UAvaShapeDynamicMeshBase * NewDynamicMesh)
```

AST · строки 34–47

```
36 Записывает в DynamicMesh значение NewDynamicMesh
37 Вызывает DynamicMesh->SetFlags(RF_Transactional)
39 Вызывает AddInstanceComponent(DynamicMesh)
41 Вызывает NewDynamicMesh->OnComponentCreated()
42 Вызывает NewDynamicMesh->RegisterComponent()
44 Ветка препроцессора — #if WITH_EDITOR
45   Вызывает RerunConstructionScripts()
```

<a id="sym-846450"></a>

## AAvaShapeActor::GetDefaultActorLabel

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/AvaShapeActor.cpp, строка 50 · function

```
FString AAvaShapeActor::GetDefaultActorLabel() const
```

AST · строки 50–55

```
52 Возвращает DynamicMesh ? DynamicMesh->GetMeshName() : TEXT("Shape")
```

<a id="sym-846451"></a>

## AAvaShapeActor::PostEditUndo

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/AvaShapeActor.cpp, строка 57 · function

```
void AAvaShapeActor::PostEditUndo()
```

AST · строки 57–66

```
60 Если (DynamicMesh && !IsValid(DynamicMesh))
62   Вызывает DynamicMesh->ClearGarbage()
65 Вызывает Super::PostEditUndo()
```

<a id="sym-846452"></a>

## AAvaShapeActor::GetColorData

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/AvaShapeActor.cpp, строка 69 · function

```
FAvaColorChangeData AAvaShapeActor::GetColorData() const
```

AST · строки 69–77

```
71 Если (!DynamicMesh)
73   Возвращает FAvaColorChangeData(EAvaColorStyle::None, FLinearColor::White, FLinearColor::White, true)
76 Возвращает DynamicMesh->GetActiveColor()
```

<a id="sym-846453"></a>

## AAvaShapeActor::SetColorData

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/AvaShapeActor.cpp, строка 79 · function

```
void AAvaShapeActor::SetColorData(const FAvaColorChangeData & NewColorData)
```

AST · строки 79–87

```
81 Если (!DynamicMesh)
83   Завершает вызов без значения
86 Вызывает DynamicMesh->OnColorPicked(NewColorData)
```

<a id="sym-846454"></a>

## AAvaShapeActor::PostInitProperties

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/AvaShapeActor.cpp, строка 89 · function

```
void AAvaShapeActor::PostInitProperties()
```

AST · строки 89–102

```
91 Вызывает Super::PostInitProperties()
93 Если (ShapeMeshComponent && !HasAnyFlags(RF_ClassDefaultObject))
95   Объявляет — const UAvaShapeSettings* const Settings = GetDefault<UAvaShapeSettings>();
96   Если (Settings && Settings->ShouldForceDisableShapeCollision())
98     Вызывает ShapeMeshComponent->SetCollisionProfileName(UCollisionProfile::NoCollision_ProfileName)
99     Записывает в ShapeMeshComponent->bEnableComplexCollision значение false
```

<a id="sym-846455"></a>

## AAvaShapeActor::GetLocalSnapPoints

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/AvaShapeActor.cpp, строка 104 · function

```
TArray<FAvaSnapPoint> AAvaShapeActor::GetLocalSnapPoints() const
```

AST · строки 104–112

```
106 Если (DynamicMesh)
108   Возвращает DynamicMesh->GetLocalSnapPoints()
111 Возвращает {}
```

<a id="sym-846456"></a>

## AAvaShapeActor::GetModeDetailsObject_Implementation

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/AvaShapeActor.cpp, строка 114 · function

```
UObject * AAvaShapeActor::GetModeDetailsObject_Implementation() const
```

Возвращает результат DynamicMesh.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–117

```
116 Возвращает DynamicMesh.Get()
```

<a id="sym-846457"></a>

## AAvaShapeActor::RefreshParametricMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/AvaShapeActor.cpp, строка 119 · function

```
void AAvaShapeActor::RefreshParametricMaterial()
```

AST · строки 119–125

```
121 Если (DynamicMesh)
123   Вызывает DynamicMesh->RefreshParametricMaterial()
```

<a id="sym-846458"></a>

## UAvaShapeBuildSystem::FindBuildSystem

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/AvaShapeBuildSystem.cpp, строка 33 · function

```
UAvaShapeBuildSystem * UAvaShapeBuildSystem::FindBuildSystem(TNotNull<const UObject * > InContextObject)
```

AST · строки 33–40

```
35 Если (UWorld* const World = InContextObject->GetWorld())
37   Возвращает World->GetSubsystem<UAvaShapeBuildSystem>()
39 Возвращает nullptr
```

<a id="sym-846459"></a>

## UAvaShapeBuildSystem::QueueShapeBuild

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/AvaShapeBuildSystem.cpp, строка 42 · function

```
void UAvaShapeBuildSystem::QueueShapeBuild(UAvaShapeDynamicMeshBase * InShape)
```

AST · строки 42–51

```
44 Если (!InShape)
46   Завершает вызов без значения
50 Вызывает QueuedShapes.AddUnique(InShape)
```

<a id="sym-846460"></a>

## UAvaShapeBuildSystem::DoesSupportWorldType

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/AvaShapeBuildSystem.cpp, строка 53 · function

```
bool UAvaShapeBuildSystem::DoesSupportWorldType(const EWorldType::Type InWorldType) const
```

Результат определяет оператор != для левого операнда InWorldType и правого операнда EWorldType::None.

AST · строки 53–56

```
55 Возвращает InWorldType != EWorldType::None
```

<a id="sym-846461"></a>

## UAvaShapeBuildSystem::IsTickableInEditor

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/AvaShapeBuildSystem.cpp, строка 58 · function

```
bool UAvaShapeBuildSystem::IsTickableInEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 58–61

```
60 Возвращает true
```

<a id="sym-846462"></a>

## UAvaShapeBuildSystem::Tick

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/AvaShapeBuildSystem.cpp, строка 63 · function

```
void UAvaShapeBuildSystem::Tick(float InDeltaTime)
```

Передаёт управление BuildShapes без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 63–66

```
65 Вызывает BuildShapes()
```

<a id="sym-846463"></a>

## UAvaShapeBuildSystem::GetStatId

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/AvaShapeBuildSystem.cpp, строка 68 · function

```
TStatId UAvaShapeBuildSystem::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами UAvaShapeBuildSubsystem, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 68–71

```
70 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(UAvaShapeBuildSubsystem, STATGROUP_Tickables)
```

<a id="sym-846464"></a>

## UAvaShapeBuildSystem::FShapeBuild::FShapeBuild

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/AvaShapeBuildSystem.cpp, строка 73 · function

```
UAvaShapeBuildSystem::FShapeBuild::FShapeBuild(TNotNull<UAvaShapeDynamicMeshBase * > InShapeBuilder,const UActorModifierCoreSubsystem * InModifierSystem)
```

Границы Ctags · строки 73–77

```
76 Пустое тело функции.
```

<a id="sym-846465"></a>

## UAvaShapeBuildSystem::BuildShapes

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/AvaShapeBuildSystem.cpp, строка 79 · function

```
void UAvaShapeBuildSystem::BuildShapes()
```

AST · строки 79–165

```
81 Если (QueuedShapes.IsEmpty())
83   Завершает вызов без значения
86 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UAvaShapeBuildSubsystem::BuildShapes)
89 Объявляет — TArray<FShapeBuild> ParallelBuilds;
90 Вызывает ParallelBuilds.Reserve(QueuedShapes.Num())
93 Объявляет — TArray<FShapeBuild> GameThreadBuilds;
95 Объявляет — const UActorModifierCoreSubsystem* const ModifierSubsystem = UActorModifierCoreSubsystem::Get();
96 Перебор — for (const TWeakObjectPtr<UAvaShapeDynamicMeshBase>& ShapeWeak : QueuedShapes)
98   Объявляет — UAvaShapeDynamicMeshBase* const Shape = ShapeWeak.Get();
99   Если (!Shape)
101     Переходит к следующей итерации — continue;
104   Если (Shape->CanUpdateMeshInAnyThread())
106     Вызывает ParallelBuilds.Emplace(Shape, ModifierSubsystem)
108   Иначе
110     Вызывает GameThreadBuilds.Emplace(Shape, ModifierSubsystem)
113 Вызывает QueuedShapes.Empty()
115 Если (GameThreadBuilds.IsEmpty() && ParallelBuilds.IsEmpty())
117   Завершает вызов без значения
120 Вызывает Algo::ForEach(GameThreadBuilds, Projection(&FShapeBuild::Shape, &UAvaShapeDynamicMeshBase::PreUpdateMesh))
121 Вызывает Algo::ForEach(ParallelBuilds , Projection(&FShapeBuild::Shape, &UAvaShapeDynamicMeshBase::PreUpdateMesh))
123 Объявляет — const UAvaShapeDynamicMeshBase::FMeshUpdateContext ParallelUpdateContext { .bParallel = true };
131 Объявляет — constexpr EParallelForFlags ParallelForFlags = EParallelForFlags::Unbalanced;
133 Ветка препроцессора — #if USING_INSTRUMENTATION
134   Объявляет — UE::Sanitizer::RaceDetector::FRaceDetectorScope RaceDetectorScope(UE::AvaShape::Private::GDetectRaceDuringBuild);
137 Вызывает ParallelForWithPreWork(ParallelBuilds.Num(), [&ParallelBuilds, &ParallelUpdateContext](int32 InBuildIndex) { ParallelBuilds[InBuildIndex].Shape->UpdateMesh(ParallelUpdateContext); }, [&GameThreadBuilds]() { const UAvaShapeDynamicMeshBase::FMeshUpdateContext GameThreadUpdateContext { .bParallel = false }; for (FShapeBuild& Build : GameThreadBuilds) { Build.Shape->UpdateMesh(GameThreadUpdateContext); } }, ParallelForFlags)
155 Вызывает Algo::ForEach(GameThreadBuilds, Projection(&FShapeBuild::Shape, &UAvaShapeDynamicMeshBase::PostUpdateMesh))
156 Вызывает Algo::ForEach(ParallelBuilds , Projection(&FShapeBuild::Shape, &UAvaShapeDynamicMeshBase::PostUpdateMesh))
161 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UAvaShapeBuildSubsystem::BuildShapes_UnlockModifierExecutions)
162 Вызывает GameThreadBuilds.Empty()
163 Вызывает ParallelBuilds.Empty()
```

<a id="sym-846466"></a>

## UAvaShapeBuildSystem::BuildShapes::__anon2e5a3a140102

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/AvaShapeBuildSystem.cpp, строка 139 · function

```
UAvaShapeBuildSystem::BuildShapes::__anon2e5a3a140102(int32 InBuildIndex)
```

Лямбда AST · строки 139–141

```
138 Захват лямбды — [&ParallelBuilds, &ParallelUpdateContext]
140 Вызывает ParallelBuilds[InBuildIndex].Shape->UpdateMesh(ParallelUpdateContext)
```

<a id="sym-846467"></a>

## UAvaShapeBuildSystem::BuildShapes::__anon2e5a3a140202

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/AvaShapeBuildSystem.cpp, строка 143 · function

```
UAvaShapeBuildSystem::BuildShapes::__anon2e5a3a140202()
```

Лямбда AST · строки 143–152

```
142 Захват лямбды — [&GameThreadBuilds]
144 Объявляет — const UAvaShapeDynamicMeshBase::FMeshUpdateContext GameThreadUpdateContext { .bParallel = false };
148 Перебор — for (FShapeBuild& Build : GameThreadBuilds)
150   Вызывает Build.Shape->UpdateMesh(GameThreadUpdateContext)
```

<a id="sym-846468"></a>

## UAvaShapeBuildSystem::FindBuildSystem

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/AvaShapeBuildSystem.h, строка 20 · prototype

```
UAvaShapeBuildSystem * UAvaShapeBuildSystem::FindBuildSystem(TNotNull<const UObject * > InContextObject)
```

[Разбор связанной реализации](symbols-0847.md#sym-846458)

Комментарий исходника

```
Returns the build system for the given context object
```

<a id="sym-846469"></a>

## UAvaShapeBuildSystem::QueueShapeBuild

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/AvaShapeBuildSystem.h, строка 22 · prototype

```
void UAvaShapeBuildSystem::QueueShapeBuild(UAvaShapeDynamicMeshBase * InShape)
```

[Разбор связанной реализации](symbols-0847.md#sym-846459)

<a id="sym-846470"></a>

## UAvaShapeBuildSystem::DoesSupportWorldType

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/AvaShapeBuildSystem.h, строка 25 · prototype

```
bool UAvaShapeBuildSystem::DoesSupportWorldType(const EWorldType::Type InWorldType) const
```

[Разбор связанной реализации](symbols-0847.md#sym-846460)

Комментарий исходника

```
~ Begin UWorldSubsystem
```

<a id="sym-846471"></a>

## UAvaShapeBuildSystem::IsTickableInEditor

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/AvaShapeBuildSystem.h, строка 29 · prototype

```
bool UAvaShapeBuildSystem::IsTickableInEditor() const
```

[Разбор связанной реализации](symbols-0847.md#sym-846461)

Комментарий исходника

```
~ Begin FTickableGameObject
```

<a id="sym-846472"></a>

## UAvaShapeBuildSystem::Tick

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/AvaShapeBuildSystem.h, строка 30 · prototype

```
void UAvaShapeBuildSystem::Tick(float InDeltaTime)
```

[Разбор связанной реализации](symbols-0847.md#sym-846462)

<a id="sym-846473"></a>

## UAvaShapeBuildSystem::GetStatId

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/AvaShapeBuildSystem.h, строка 31 · prototype

```
TStatId UAvaShapeBuildSystem::GetStatId() const
```

[Разбор связанной реализации](symbols-0847.md#sym-846463)

<a id="sym-846474"></a>

## UAvaShapeBuildSystem::FShapeBuild::FShapeBuild

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/AvaShapeBuildSystem.h, строка 37 · prototype

```
UAvaShapeBuildSystem::FShapeBuild::FShapeBuild(TNotNull<UAvaShapeDynamicMeshBase * > InShapeBuilder,const UActorModifierCoreSubsystem * InModifierSystem)
```

[Разбор связанной реализации](symbols-0847.md#sym-846464)

<a id="sym-846475"></a>

## UAvaShapeBuildSystem::BuildShapes

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/AvaShapeBuildSystem.h, строка 43 · prototype

```
void UAvaShapeBuildSystem::BuildShapes()
```

[Разбор связанной реализации](symbols-0847.md#sym-846465)

<a id="sym-846476"></a>

## UE::Ava::Private::GetTargetTranslucency

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/AvaShapeMaterialBridge.cpp, строка 18 · function

```
EAvaShapeParametricMaterialTranslucency UE::Ava::Private::GetTargetTranslucency(EBlendMode InBlendMode)
```

AST · строки 18–29

```
20 Выбор ветви — switch (InBlendMode)
22   Ветка BLEND_Masked
23   Ветка BLEND_Translucent
24     Возвращает EAvaShapeParametricMaterialTranslucency::Enabled
26   Ветка default
27     Возвращает EAvaShapeParametricMaterialTranslucency::Auto
```

<a id="sym-846477"></a>

## UE::Ava::FShapeMaterialWriteSlot::FShapeMaterialWriteSlot

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/AvaShapeMaterialBridge.cpp, строка 33 · function

```
UE::Ava::FShapeMaterialWriteSlot::FShapeMaterialWriteSlot(TNotNull<UAvaShapeDynamicMeshBase * > InShape,int32 InMeshIndex)
```

AST · строки 33–38

```
34 Инициализирует — : FMaterialBridgeWriteSlot(InShape->GetMaterial(InMeshIndex), FSlotId(InMeshIndex)) , Shape(InShape) , MeshIndex(InMeshIndex)
37 Пустое тело функции.
```

<a id="sym-846478"></a>

## UE::Ava::FShapeMaterialWriteSlot::OnMaterialChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/AvaShapeMaterialBridge.cpp, строка 40 · function

```
void UE::Ava::FShapeMaterialWriteSlot::OnMaterialChanged()
```

AST · строки 40–43

```
42 Вызывает Shape->SetMaterial(MeshIndex, GetMaterial())
```

<a id="sym-846479"></a>

## UE::Ava::FShapeMaterialWriteSlot::OnFeatureRequest

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/AvaShapeMaterialBridge.cpp, строка 45 · function

```
bool UE::Ava::FShapeMaterialWriteSlot::OnFeatureRequest(TConstStructView<FAvaMaterialBridgeFeature> InFeature)
```

AST · строки 45–62

```
48 Если (const FAvaMaterialBridgeBlendModeFeature* BlendModeFeature = InFeature.GetPtr<FAvaMaterialBridgeBlendModeFeature>())
50   Объявляет — const EAvaShapeParametricMaterialTranslucency TargetTranslucency = Private::GetTargetTranslucency(BlendModeFeature->BlendMode);
52   Объявляет — FAvaShapeParametricMaterial* const ParametricMaterial = Shape->GetParametricMaterialPtr(MeshIndex);
53   Если (ParametricMaterial && ParametricMaterial->GetTranslucency() != TargetTranslucency && Shape->GetMaterialType(MeshIndex) == EMaterialType::Parametric)
55     Вызывает ParametricMaterial->SetTranslucency(TargetTranslucency)
56     Вызывает SetMaterialInternal(Shape->GetMaterial(MeshIndex))
58   Возвращает true
61 Возвращает false
```

<a id="sym-846480"></a>

## UE::Ava::FShapeMaterialBridge::OnGetBridgedType

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/AvaShapeMaterialBridge.cpp, строка 64 · function

```
const UStruct * UE::Ava::FShapeMaterialBridge::OnGetBridgedType() const
```

Возвращает результат UAvaShapeDynamicMeshBase::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–67

```
66 Возвращает UAvaShapeDynamicMeshBase::StaticClass()
```

<a id="sym-846481"></a>

## UE::Ava::FShapeMaterialBridge::OnAccessSlots

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/AvaShapeMaterialBridge.cpp, строка 69 · function

```
EControlFlow UE::Ava::FShapeMaterialBridge::OnAccessSlots(const FReadSlotContext & InContext,TFunctionRef<EControlFlow (const FReadSlotContext &,const FReadSlot &)> InFunc,const FReadSlotOptions & InOptions) const
```

AST · строки 69–83

```
71 Объявляет — const UAvaShapeDynamicMeshBase& Shape = InContext.MaterialContainer.Get<const UAvaShapeDynamicMeshBase>();
73 Перебор — for (const TPair<int32, FAvaShapeMeshData>& Pair : Shape.GetMeshDatas())
75   Объявляет — const FReadSlot Slot(Pair.Value.GetMaterial(), FSlotId(Pair.Key));
76   Если (InFunc(InContext, Slot) == EControlFlow::Break)
78     Возвращает EControlFlow::Break
82 Возвращает EControlFlow::Continue
```

<a id="sym-846482"></a>

## UE::Ava::FShapeMaterialBridge::OnAccessSlots

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/AvaShapeMaterialBridge.cpp, строка 85 · function

```
EControlFlow UE::Ava::FShapeMaterialBridge::OnAccessSlots(const FWriteSlotContext & InContext,TFunctionRef<EControlFlow (const FWriteSlotContext &,FWriteSlot &)> InFunc,const FWriteSlotOptions & InOptions) const
```

AST · строки 85–104

```
87 Объявляет — UAvaShapeDynamicMeshBase& Shape = InContext.MaterialContainer.GetMutable<UAvaShapeDynamicMeshBase>();
89 Объявляет — const TSet<int32> MeshIndices = Shape.GetMeshesIndexes();
91 Перебор — for (int32 MeshIndex : MeshIndices)
93   Если (FAvaShapeMeshData* MeshData = Shape.GetMeshData(MeshIndex))
95     Объявляет — FShapeMaterialWriteSlot Slot(&Shape, MeshIndex);
96     Если (InFunc(InContext, Slot) == EControlFlow::Break)
98       Возвращает EControlFlow::Break
103 Возвращает EControlFlow::Continue
```

<a id="sym-846483"></a>

## UE::Ava::FShapeMaterialBridge::OnGetContainerStateType

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/AvaShapeMaterialBridge.cpp, строка 106 · function

```
TSubScriptStructOf<FAvaMaterialContainerState> UE::Ava::FShapeMaterialBridge::OnGetContainerStateType() const
```

Возвращает результат FContainerState::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–109

```
108 Возвращает FContainerState::StaticStruct()
```

<a id="sym-846484"></a>

## UE::Ava::FShapeMaterialBridge::OnApplyState

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/AvaShapeMaterialBridge.cpp, строка 111 · function

```
void UE::Ava::FShapeMaterialBridge::OnApplyState(const FApplyStateContext & InContext,TConstStructView<FAvaMaterialContainerState> InContainerState,const FApplyStateOptions & InOptions) const
```

AST · строки 111–135

```
113 Объявляет — UAvaShapeDynamicMeshBase& Shape = InContext.MaterialContainer.GetMutable<UAvaShapeDynamicMeshBase>();
114 Объявляет — const FContainerState& ContainerState = InContainerState.Get<FContainerState>();
116 Если (ContainerState.Meshes.IsEmpty())
118   Завершает вызов без значения
121 Перебор — for (const FAvaShapeMaterialContainerStateMesh& Mesh : ContainerState.Meshes)
123   Если (Mesh.MaterialType == EMaterialType::Parametric)
125     Если (FAvaShapeParametricMaterial* ParametricMaterial = Shape.GetParametricMaterialPtr(Mesh.Index))
127       Записывает в *ParametricMaterial значение Mesh.ParametricMaterial
130   Вызывает Shape.SetMaterialType(Mesh.Index, Mesh.MaterialType)
131   Вызывает Shape.SetMaterial(Mesh.Index, Mesh.Material)
134 Вызывает Shape.MarkRenderStateDirty()
```

<a id="sym-846485"></a>

## UE::Ava::FShapeMaterialBridge::OnStoreState

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/AvaShapeMaterialBridge.cpp, строка 137 · function

```
void UE::Ava::FShapeMaterialBridge::OnStoreState(const FStoreStateContext & InContext,TStructView<FAvaMaterialContainerState> InContainerState,const FStoreStateOptions & InOptions) const
```

AST · строки 137–159

```
139 Объявляет — const UAvaShapeDynamicMeshBase& Shape = InContext.MaterialContainer.Get<const UAvaShapeDynamicMeshBase>();
140 Объявляет — FContainerState& StateData = InContainerState.Get<FContainerState>();
142 Вызывает StateData.Meshes.Reset()
144 Перебор — for (int32 MeshIndex : Shape.GetMeshesIndexes())
146   Если (const FAvaShapeMeshData* MeshData = Shape.GetMeshData(MeshIndex))
148     Объявляет — FAvaShapeMaterialContainerStateMesh& MeshState = StateData.Meshes.AddDefaulted_GetRef();
149     Записывает в MeshState.Index значение MeshIndex
150     Записывает в MeshState.Material значение MeshData->GetMaterial()
151     Записывает в MeshState.MaterialType значение MeshData->GetMaterialType()
153     Если (MeshState.MaterialType == EMaterialType::Parametric)
155       Записывает в MeshState.ParametricMaterial значение MeshData->GetParametricMaterial()
```

<a id="sym-846486"></a>

## FAvaShapeMesh::Clear

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/AvaShapeMesh.cpp, строка 7 · function

```
void FAvaShapeMesh::Clear()
```

AST · строки 7–15

```
9 Вызывает Vertices.Empty()
10 Вызывает Triangles.Empty()
11 Вызывает Normals.Empty()
12 Вызывает UVs.Empty()
13 Вызывает VertexColours.Empty()
14 Вызывает NewTriangleQueue.Empty()
```

<a id="sym-846487"></a>

## FAvaShapeMesh::ClearIds

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/AvaShapeMesh.cpp, строка 17 · function

```
void FAvaShapeMesh::ClearIds()
```

AST · строки 17–24

```
19 Вызывает TriangleIds.Empty()
20 Вызывает VerticeIds.Empty()
21 Вызывает UVIds.Empty()
22 Вызывает NormalIds.Empty()
23 Вызывает ColourIds.Empty()
```

<a id="sym-846488"></a>

## FAvaShapeMesh::AddTriangle

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/AvaShapeMesh.cpp, строка 26 · function

```
void FAvaShapeMesh::AddTriangle(int32 A,int32 B,int32 C)
```

AST · строки 26–31

```
28 Вызывает Triangles.Add(A)
29 Вызывает Triangles.Add(B)
30 Вызывает Triangles.Add(C)
```

<a id="sym-846489"></a>

## FAvaShapeMesh::EnqueueTriangleIndex

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/AvaShapeMesh.cpp, строка 33 · function

```
void FAvaShapeMesh::EnqueueTriangleIndex(int32 A)
```

AST · строки 33–54

```
35 Вызывает NewTriangleQueue.Add(A)
37 Если (NewTriangleQueue.Num() == 3)
39   Если (NewTriangleQueue[0] != NewTriangleQueue[1] && NewTriangleQueue[0] != NewTriangleQueue[2] && NewTriangleQueue[1] != NewTriangleQueue[2])
43     Вызывает Triangles.Add(NewTriangleQueue[0])
44     Вызывает Triangles.Add(NewTriangleQueue[1])
45     Вызывает Triangles.Add(NewTriangleQueue[2])
47   Иначе
49     Вызывает UE_LOGF(LogTemp, Log, "FAvaShapeMesh: Bad Triangle! %d %d %d", NewTriangleQueue[0], NewTriangleQueue[1], NewTriangleQueue[2])
52   Вызывает NewTriangleQueue.Empty()
```

<a id="sym-846490"></a>

## UE::Ava::FShapeMeshComponentMaterialBridge::OnGetBridgedType

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/AvaShapeMeshComponentMaterialBridge.cpp, строка 10 · function

```
const UStruct * UE::Ava::FShapeMeshComponentMaterialBridge::OnGetBridgedType() const
```

Возвращает результат UDynamicMeshComponent::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–13

```
12 Возвращает UDynamicMeshComponent::StaticClass()
```

<a id="sym-846491"></a>

## UE::Ava::FShapeMeshComponentMaterialBridge::OnIsMaterialContainerSupported

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/AvaShapeMeshComponentMaterialBridge.cpp, строка 15 · function

```
bool UE::Ava::FShapeMeshComponentMaterialBridge::OnIsMaterialContainerSupported(FConstDataView InMaterialContainer) const
```

AST · строки 15–22

```
17 Объявляет — const UDynamicMeshComponent& MeshComponent = InMaterialContainer.Get<const UDynamicMeshComponent>();
19 Объявляет — const AAvaShapeActor* ShapeActor = Cast<AAvaShapeActor>(MeshComponent.GetOuter());
21 Возвращает ShapeActor && ShapeActor->GetShapeMeshComponent() == &MeshComponent
```

<a id="sym-846492"></a>

## FAvaShapeParametricMaterial::FAvaShapeParametricMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/AvaShapeParametricMaterial.cpp, строка 20 · function

```
FAvaShapeParametricMaterial::FAvaShapeParametricMaterial(const FAvaShapeParametricMaterial & Other)
```

AST · строки 20–34

```
22 Записывает в bUseUnlitMaterial значение Other.bUseUnlitMaterial
23 Записывает в Translucency значение Other.Translucency
24 Записывает в bUseTwoSidedMaterial значение Other.bUseTwoSidedMaterial
25 Записывает в Texture значение Other.Texture
26 Записывает в ColorA значение Other.ColorA
27 Записывает в ColorB значение Other.ColorB
28 Записывает в GradientOffset значение Other.GradientOffset
29 Записывает в Style значение Other.Style
30 Записывает в ActiveInstanceIndex значение Other.ActiveInstanceIndex
32 Записывает в DefaultMaterials значение Other.DefaultMaterials
33 Вызывает InstanceMaterials.SetNum(DefaultMaterials.Num(), EAllowShrinking::No)
```

<a id="sym-846493"></a>

## FAvaShapeParametricMaterial::operator =

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/AvaShapeParametricMaterial.cpp, строка 36 · function

```
FAvaShapeParametricMaterial & FAvaShapeParametricMaterial::operator =(const FAvaShapeParametricMaterial & Other)
```

Границы Ctags · строки 36–52

```
38 Записывает в bUseUnlitMaterial значение Other.bUseUnlitMaterial
39 Записывает в Translucency значение Other.Translucency
40 Записывает в bUseTwoSidedMaterial значение Other.bUseTwoSidedMaterial
41 Записывает в Texture значение Other.Texture
42 Записывает в ColorA значение Other.ColorA
43 Записывает в ColorB значение Other.ColorB
44 Записывает в GradientOffset значение Other.GradientOffset
45 Записывает в Style значение Other.Style
46 Записывает в ActiveInstanceIndex значение Other.ActiveInstanceIndex
48 Записывает в DefaultMaterials значение Other.DefaultMaterials
49 Вызывает InstanceMaterials.SetNum(DefaultMaterials.Num(), EAllowShrinking::No)
51 Возвращает *this
```

<a id="sym-846494"></a>

## FAvaShapeParametricMaterial::GetDefaultMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/AvaShapeParametricMaterial.cpp, строка 54 · function

```
UMaterialInterface * FAvaShapeParametricMaterial::GetDefaultMaterial() const
```

AST с фрагментами · строки 54–61

```
56 Вызывает LoadDefaultMaterials()
58 Объявляет — const int32 Index = GetActiveInstanceIndex();
59 Вызывает check(DefaultMaterials.IsValidIndex(Index))
60 Возвращает DefaultMaterials[Index]
```

<a id="sym-846495"></a>

## FAvaShapeParametricMaterial::LoadDefaultMaterials

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/AvaShapeParametricMaterial.cpp, строка 63 · function

```
void FAvaShapeParametricMaterial::LoadDefaultMaterials() const
```

AST · строки 63–113

```
65 Если (DefaultMaterials.Num() == MaterialTypeCount)
67   Завершает вызов без значения
70 Объявляет — FAvaShapeParametricMaterial* MutableThis = const_cast<FAvaShapeParametricMaterial*>(this);
72 Если (!MutableThis)
74   Завершает вызов без значения
77 Вызывает MutableThis->DefaultMaterials.Empty(MaterialTypeCount)
79 Объявляет — static const TCHAR* LitOpaqueMaterialPath = TEXT("/Avalanche/ToolboxResources/M_Toolbox_Opaque_Lit.M_Toolbox_Opaque_Lit");
80 Объявляет — UMaterialInterface* DefaultLitMaterialOpaque = LoadObject<UMaterialInterface>(nullptr, LitOpaqueMaterialPath);
81 Вызывает MutableThis->DefaultMaterials.Add(DefaultLitMaterialOpaque)
83 Объявляет — static const TCHAR* LitTranslucentMaterialPath = TEXT("/Avalanche/ToolboxResources/M_Toolbox_Translucent_Lit.M_Toolbox_Translucent_Lit");
84 Объявляет — UMaterialInterface* DefaultLitMaterialTranslucent = LoadObject<UMaterialInterface>(nullptr, LitTranslucentMaterialPath);
85 Вызывает MutableThis->DefaultMaterials.Add(DefaultLitMaterialTranslucent)
87 Объявляет — static const TCHAR* UnlitOpaqueMaterialPath = TEXT("/Avalanche/ToolboxResources/M_Toolbox_Opaque_Unlit.M_Toolbox_Opaque_Unlit");
88 Объявляет — UMaterialInterface* DefaultUnlitMaterialOpaque = LoadObject<UMaterialInterface>(nullptr, UnlitOpaqueMaterialPath);
89 Вызывает MutableThis->DefaultMaterials.Add(DefaultUnlitMaterialOpaque)
91 Объявляет — static const TCHAR* UnlitTranslucentMaterialPath = TEXT("/Avalanche/ToolboxResources/M_Toolbox_Translucent_Unlit.M_Toolbox_Translucent_Unlit");
92 Объявляет — UMaterialInterface* DefaultUnlitMaterialTranslucent = LoadObject<UMaterialInterface>(nullptr, UnlitTranslucentMaterialPath);
93 Вызывает MutableThis->DefaultMaterials.Add(DefaultUnlitMaterialTranslucent)
96 Объявляет — static const TCHAR* LitOpaqueOneSidedMaterialPath = TEXT("/Avalanche/ToolboxResources/M_Toolbox_Opaque_Lit_Onesided.M_Toolbox_Opaque_Lit_Onesided");
97 Объявляет — UMaterialInterface* DefaultLitOneSidedMaterialOpaque = LoadObject<UMaterialInterface>(nullptr, LitOpaqueOneSidedMaterialPath);
98 Вызывает MutableThis->DefaultMaterials.Add(DefaultLitOneSidedMaterialOpaque)
100 Объявляет — static const TCHAR* LitTranslucentOneSidedMaterialPath = TEXT("/Avalanche/ToolboxResources/M_Toolbox_Translucent_Lit_Onesided.M_Toolbox_Translucent_Lit_Onesided");
101 Объявляет — UMaterialInterface* DefaultLitOneSidedMaterialTranslucent = LoadObject<UMaterialInterface>(nullptr, LitTranslucentOneSidedMaterialPath);
102 Вызывает MutableThis->DefaultMaterials.Add(DefaultLitOneSidedMaterialTranslucent)
104 Объявляет — static const TCHAR* UnlitOpaqueOneSidedMaterialPath = TEXT("/Avalanche/ToolboxResources/M_Toolbox_Opaque_Unlit_Onesided.M_Toolbox_Opaque_Unlit_Onesided");
105 Объявляет — UMaterialInterface* DefaultUnlitOneSidedMaterialOpaque = LoadObject<UMaterialInterface>(nullptr, UnlitOpaqueOneSidedMaterialPath);
106 Вызывает MutableThis->DefaultMaterials.Add(DefaultUnlitOneSidedMaterialOpaque)
108 Объявляет — static const TCHAR* UnlitTranslucentOneSidedMaterialPath = TEXT("/Avalanche/ToolboxResources/M_Toolbox_Translucent_Unlit_Onesided.M_Toolbox_Translucent_Unlit_Onesided");
109 Объявляет — UMaterialInterface* DefaultUnlitOneSidedMaterialTranslucent = LoadObject<UMaterialInterface>(nullptr, UnlitTranslucentOneSidedMaterialPath);
110 Вызывает MutableThis->DefaultMaterials.Add(DefaultUnlitOneSidedMaterialTranslucent)
112 Вызывает MutableThis->InstanceMaterials.SetNum(DefaultMaterials.Num(), EAllowShrinking::No)
```

<a id="sym-846496"></a>

## FAvaShapeParametricMaterial::SetUseTwoSidedMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/AvaShapeParametricMaterial.cpp, строка 115 · function

```
void FAvaShapeParametricMaterial::SetUseTwoSidedMaterial(bool bInUse)
```

AST · строки 115–124

```
117 Если (bInUse == bUseTwoSidedMaterial)
119   Завершает вызов без значения
122 Записывает в bUseTwoSidedMaterial значение bInUse
123 Вызывает OnMaterialParameterUpdated()
```

<a id="sym-846497"></a>

## FAvaShapeParametricMaterial::SetMaterialParameterValues

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/AvaShapeParametricMaterial.cpp, строка 126 · function

```
void FAvaShapeParametricMaterial::SetMaterialParameterValues(UMaterialInstanceDynamic * InMaterialInstance,bool bInNotifyUpdate) const
```

AST · строки 126–160

```
128 Если (!IsValid(InMaterialInstance))
130   Завершает вызов без значения
133 Вызывает InMaterialInstance->SetScalarParameterValue(FAvaShapeParametricMaterial::StyleParameterName, static_cast<float>(Style))
135 Выбор ветви — switch (Style)
137   Ветка EAvaShapeParametricMaterialStyle::Solid
138     Вызывает InMaterialInstance->SetVectorParameterValue(FAvaShapeParametricMaterial::ColorAParameterName, ColorA)
139     Выходит из ближайшего цикла или switch — break;
140   Ветка EAvaShapeParametricMaterialStyle::LinearGradient
141     Вызывает InMaterialInstance->SetVectorParameterValue(FAvaShapeParametricMaterial::ColorAParameterName, ColorA)
142     Вызывает InMaterialInstance->SetVectorParameterValue(FAvaShapeParametricMaterial::ColorBParameterName, ColorB)
143     Вызывает InMaterialInstance->SetScalarParameterValue(FAvaShapeParametricMaterial::GradientOffsetParameterName, GradientOffset)
144     Вызывает InMaterialInstance->SetScalarParameterValue(FAvaShapeParametricMaterial::GradientRotationParameterName, GradientRotation)
145     Выходит из ближайшего цикла или switch — break;
146   Ветка EAvaShapeParametricMaterialStyle::Texture
147     Вызывает InMaterialInstance->SetTextureParameterValue(FAvaShapeParametricMaterial::TextureParameterName, Texture)
148     Выходит из ближайшего цикла или switch — break;
151 Если (bInNotifyUpdate && InstanceMaterials.IsValidIndex(ActiveInstanceIndex) && InstanceMaterials[ActiveInstanceIndex] == InMaterialInstance)
155   Если (OnMaterialParameterChangedDelegate.IsBound())
157     Вызывает OnMaterialParameterChangedDelegate.Broadcast(*this)
```

<a id="sym-846498"></a>

## FAvaShapeParametricMaterial::PostEditChange

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/AvaShapeParametricMaterial.cpp, строка 162 · function

```
void FAvaShapeParametricMaterial::PostEditChange(TConstArrayView<FName> InPropertyNames)
```

AST · строки 162–183

```
164 Объявляет — static const TArray<FName> PropertyNames = { GET_MEMBER_NAME_CHECKED(FAvaShapeParametricMaterial, Style), GET_MEMBER_NAME_CHECKED(FAvaShapeParametricMaterial, Texture), GET_MEMBER_NAME_CHECKED(FAvaShapeParametricMaterial, ColorA), GET_MEMBER_NAME_CHECKED(FAvaShapeParametricMaterial, ColorB), GET_MEMBER_NAME_CHECKED(FAvaShapeParametricMaterial, GradientOffset), GET_MEMBER_NAME_CHECKED(FAvaShapeParametricMaterial, GradientRotation), GET_MEMBER_NAME_CHECKED(FAvaShapeParametricMaterial, bUseUnlitMaterial), GET_MEMBER_NAME_CHECKED(FAvaShapeParametricMaterial, bUseTwoSidedMaterial), GET_MEMBER_NAME_CHECKED(FAvaShapeParametricMaterial, Translucency), };
177 Объявляет — const FName MemberPropertyName = !InPropertyNames.IsEmpty() ? InPropertyNames.Last() : NAME_None;
179 Если (PropertyNames.Contains(MemberPropertyName))
181   Вызывает OnMaterialParameterUpdated()
```

<a id="sym-846499"></a>

## FAvaShapeParametricMaterial::ShouldUseTranslucentMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/AvaShapeParametricMaterial.cpp, строка 185 · function

```
bool FAvaShapeParametricMaterial::ShouldUseTranslucentMaterial() const
```

AST · строки 185–193

```
187 Если (Translucency == EAvaShapeParametricMaterialTranslucency::Auto)
189   Возвращает ColorA.A < 1.f || ColorB.A < 1.f
192 Возвращает Translucency == EAvaShapeParametricMaterialTranslucency::Enabled
```

<a id="sym-846500"></a>

## FAvaShapeParametricMaterial::OnMaterialParameterUpdated

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/AvaShapeParametricMaterial.cpp, строка 195 · function

```
void FAvaShapeParametricMaterial::OnMaterialParameterUpdated()
```

AST · строки 195–212

```
197 Объявляет — const int32 PreviousActiveIndex = ActiveInstanceIndex;
198 Объявляет — const int32 NewActiveIndex = GetActiveInstanceIndex();
200 Если (PreviousActiveIndex != NewActiveIndex)
202   Если (OnMaterialChangedDelegate.IsBound())
204     Вызывает OnMaterialChangedDelegate.Broadcast(*this)
208 Перебор — for (const TObjectPtr<UMaterialInstanceDynamic>& Material : InstanceMaterials)
210   Вызывает SetMaterialParameterValues(Material, true)
```

<a id="sym-846501"></a>

## FAvaShapeParametricMaterial::GetActiveInstanceIndex

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/AvaShapeParametricMaterial.cpp, строка 214 · function

```
int32 FAvaShapeParametricMaterial::GetActiveInstanceIndex() const
```

AST · строки 214–223

```
216 Объявляет — FAvaShapeParametricMaterial* MutableThis = const_cast<FAvaShapeParametricMaterial*>(this);
218 Записывает в MutableThis->ActiveInstanceIndex значение (ShouldUseTranslucentMaterial() ? Translucent : Opaque) + (bUseUnlitMaterial ? Unlit : Lit) + (bUseTwoSidedMaterial ? TwoSided : OneSided)
222 Возвращает MutableThis->ActiveInstanceIndex
```

<a id="sym-846502"></a>

## FAvaShapeParametricMaterial::CreateMaterialInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/AvaShapeParametricMaterial.cpp, строка 225 · function

```
UMaterialInstanceDynamic * FAvaShapeParametricMaterial::CreateMaterialInstance(UObject * InOuter)
```

AST · строки 225–250

```
227 Если (!IsValid(InOuter))
229   Возвращает nullptr
232 Объявляет — UMaterialInterface* ParentMaterial = GetDefaultMaterial();
234 Если (!ParentMaterial)
236   Возвращает nullptr
239 Объявляет — UMaterialInstanceDynamic* MaterialInstance = UMaterialInstanceDynamic::Create( ParentMaterial, InOuter );
244 Объявляет — const int32 Index = GetActiveInstanceIndex();
245 Записывает в InstanceMaterials[Index] значение MaterialInstance
247 Вызывает OnMaterialParameterUpdated()
249 Возвращает MaterialInstance
```

<a id="sym-846503"></a>

## FAvaShapeParametricMaterial::CopyFromMaterialParameters

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/AvaShapeParametricMaterial.cpp, строка 252 · function

```
bool FAvaShapeParametricMaterial::CopyFromMaterialParameters(UMaterialInstance * InMaterial)
```

AST · строки 252–290

```
254 Если (!IsParametricMaterial(InMaterial, true))
256   Возвращает false
259 Объявляет — float InputStyle;
260 Если (InMaterial->GetScalarParameterValue(FMaterialParameterInfo(FAvaShapeParametricMaterial::StyleParameterName), InputStyle))
262   Записывает в Style значение static_cast<EAvaShapeParametricMaterialStyle>(FMath::TruncToInt(InputStyle))
265 Объявляет — FLinearColor InputColorA;
266 Если (InMaterial->GetVectorParameterValue(FMaterialParameterInfo(FAvaShapeParametricMaterial::ColorAParameterName), InputColorA))
268   Записывает в ColorA значение InputColorA
271 Объявляет — FLinearColor InputColorB;
272 Если (InMaterial->GetVectorParameterValue(FMaterialParameterInfo(FAvaShapeParametricMaterial::ColorBParameterName), InputColorB))
274   Записывает в ColorB значение InputColorB
277 Объявляет — float InputOffset;
278 Если (InMaterial->GetScalarParameterValue(FMaterialParameterInfo(FAvaShapeParametricMaterial::GradientOffsetParameterName), InputOffset))
280   Записывает в GradientOffset значение InputOffset
283 Объявляет — UTexture* InputTexture;
284 Если (InMaterial->GetTextureParameterValue(FMaterialParameterInfo(FAvaShapeParametricMaterial::TextureParameterName), InputTexture))
286   Записывает в Texture значение InputTexture
289 Возвращает true
```

<a id="sym-846504"></a>

## FAvaShapeParametricMaterial::IsParametricMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/AvaShapeParametricMaterial.cpp, строка 292 · function

```
bool FAvaShapeParametricMaterial::IsParametricMaterial(UMaterialInterface * InMaterial,const bool bCheckIfDefault) const
```

AST · строки 292–343

```
294 Если (!InMaterial)
296   Возвращает false
299 Объявляет — auto IsInstance = [this](const UMaterialInterface* Material) { return InstanceMaterials.Contains(Material); };
304 Объявляет — auto IsDefault = [this](const UMaterialInterface* Material) { return DefaultMaterials.Contains(Material); };
309 Объявляет — auto IsParametric = [IsInstance, IsDefault, bCheckIfDefault](const UMaterialInterface* Material) { return IsInstance(Material) || (bCheckIfDefault && IsDefault(Material)); };
315 Если (IsParametric(InMaterial))
317   Возвращает true
321 Объявляет — const UMaterialInstance* AsMaterialInstance = Cast<UMaterialInstance>(InMaterial);
322 Если (IsValid(AsMaterialInstance) && IsValid(AsMaterialInstance->Parent))
324   Объявляет — UMaterialInterface* Parent = AsMaterialInstance->Parent;
325   Цикл с условием — while (Parent)
327     Если (IsParametric(Parent))
329       Возвращает true
332     Если (const UMaterialInstance* ParentAsMaterialInstance = Cast<UMaterialInstance>(Parent))
334       Записывает в Parent значение ParentAsMaterialInstance->Parent
335       Переходит к следующей итерации — continue;
338     Выходит из ближайшего цикла или switch — break;
342 Возвращает false
```

<a id="sym-846505"></a>

## FAvaShapeParametricMaterial::IsParametricMaterial::__anondbb72fd60102

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/AvaShapeParametricMaterial.cpp, строка 300 · function

```
FAvaShapeParametricMaterial::IsParametricMaterial::__anondbb72fd60102(const UMaterialInterface* Material)
```

Лямбда AST · строки 300–302

```
299 Захват лямбды — [this]
301 Возвращает InstanceMaterials.Contains(Material)
```

<a id="sym-846506"></a>

## FAvaShapeParametricMaterial::IsParametricMaterial::__anondbb72fd60202

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/AvaShapeParametricMaterial.cpp, строка 305 · function

```
FAvaShapeParametricMaterial::IsParametricMaterial::__anondbb72fd60202(const UMaterialInterface* Material)
```

Лямбда AST · строки 305–307

```
304 Захват лямбды — [this]
306 Возвращает DefaultMaterials.Contains(Material)
```

<a id="sym-846507"></a>

## FAvaShapeParametricMaterial::IsParametricMaterial::__anondbb72fd60302

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/AvaShapeParametricMaterial.cpp, строка 310 · function

```
FAvaShapeParametricMaterial::IsParametricMaterial::__anondbb72fd60302(const UMaterialInterface* Material)
```

Лямбда AST · строки 310–312

```
309 Захват лямбды — [IsInstance, IsDefault, bCheckIfDefault]
311 Возвращает IsInstance(Material) || (bCheckIfDefault && IsDefault(Material))
```

<a id="sym-846508"></a>

## FAvaShapeParametricMaterial::GetMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/AvaShapeParametricMaterial.cpp, строка 345 · function

```
UMaterialInstanceDynamic * FAvaShapeParametricMaterial::GetMaterial() const
```

AST с фрагментами · строки 345–356

```
347 Вызывает LoadDefaultMaterials()
349 Объявляет — const int32 Index = GetActiveInstanceIndex();
350 Вызывает check(InstanceMaterials.IsValidIndex(Index))
351 Объявляет — UMaterialInstanceDynamic* Material = InstanceMaterials[Index];
353 Вызывает SetMaterialParameterValues(Material, false)
355 Возвращает Material
```

<a id="sym-846509"></a>

## FAvaShapeParametricMaterial::GetOrCreateMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/AvaShapeParametricMaterial.cpp, строка 358 · function

```
UMaterialInstanceDynamic * FAvaShapeParametricMaterial::GetOrCreateMaterial(UObject * InOuter)
```

AST · строки 358–369

```
360 Объявляет — UMaterialInstanceDynamic* Material = GetMaterial();
363 Если (Material == nullptr)
365   Записывает в Material значение CreateMaterialInstance(InOuter)
368 Возвращает Material
```

<a id="sym-846510"></a>

## FAvaShapeParametricMaterial::OnMaterialParameterChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/AvaShapeParametricMaterial.cpp, строка 371 · function

```
FAvaShapeParametricMaterial::FOnMaterialParameterChanged::RegistrationType & FAvaShapeParametricMaterial::OnMaterialParameterChanged()
```

Границы Ctags · строки 371–374

```
373 Возвращает OnMaterialParameterChangedDelegate
```

<a id="sym-846511"></a>

## FAvaShapeParametricMaterial::OnMaterialChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/AvaShapeParametricMaterial.cpp, строка 376 · function

```
FAvaShapeParametricMaterial::FOnMaterialChanged::RegistrationType & FAvaShapeParametricMaterial::OnMaterialChanged()
```

Границы Ctags · строки 376–379

```
378 Возвращает OnMaterialChangedDelegate
```

<a id="sym-846512"></a>

## FAvaShapeParametricMaterial::SetMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/AvaShapeParametricMaterial.cpp, строка 381 · function

```
void FAvaShapeParametricMaterial::SetMaterial(UMaterialInstanceDynamic * InMaterial)
```

AST · строки 381–397

```
383 Если (!IsValid(InMaterial))
385   Завершает вызов без значения
388 Если (!IsParametricMaterial(InMaterial, false))
390   Завершает вызов без значения
393 Объявляет — const int32 ActiveIndex = GetActiveInstanceIndex();
394 Записывает в InstanceMaterials[ActiveIndex] значение InMaterial
396 Вызывает OnMaterialParameterUpdated()
```

<a id="sym-846513"></a>

## FAvaShapeParametricMaterial::SetTranslucency

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/AvaShapeParametricMaterial.cpp, строка 399 · function

```
void FAvaShapeParametricMaterial::SetTranslucency(EAvaShapeParametricMaterialTranslucency InTranslucency)
```

AST · строки 399–408

```
401 Если (InTranslucency == Translucency)
403   Завершает вызов без значения
406 Записывает в Translucency значение InTranslucency
407 Вызывает OnMaterialParameterUpdated()
```

<a id="sym-846514"></a>

## FAvaShapeParametricMaterial::SetStyle

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/AvaShapeParametricMaterial.cpp, строка 410 · function

```
void FAvaShapeParametricMaterial::SetStyle(EAvaShapeParametricMaterialStyle InStyle)
```

AST · строки 410–419

```
412 Если (InStyle == Style)
414   Завершает вызов без значения
417 Записывает в Style значение InStyle
418 Вызывает OnMaterialParameterUpdated()
```

<a id="sym-846515"></a>

## FAvaShapeParametricMaterial::SetTexture

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/AvaShapeParametricMaterial.cpp, строка 421 · function

```
void FAvaShapeParametricMaterial::SetTexture(UTexture * InTexture)
```

AST · строки 421–430

```
423 Если (Texture == InTexture)
425   Завершает вызов без значения
428 Записывает в Texture значение InTexture
429 Вызывает OnMaterialParameterUpdated()
```

<a id="sym-846516"></a>

## FAvaShapeParametricMaterial::SetPrimaryColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/AvaShapeParametricMaterial.cpp, строка 432 · function

```
void FAvaShapeParametricMaterial::SetPrimaryColor(const FLinearColor & InColor)
```

AST · строки 432–441

```
434 Если (InColor.Equals(ColorA))
436   Завершает вызов без значения
439 Записывает в ColorA значение InColor
440 Вызывает OnMaterialParameterUpdated()
```

<a id="sym-846517"></a>

## FAvaShapeParametricMaterial::SetSecondaryColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/AvaShapeParametricMaterial.cpp, строка 443 · function

```
void FAvaShapeParametricMaterial::SetSecondaryColor(const FLinearColor & InColor)
```

AST · строки 443–452

```
445 Если (InColor.Equals(ColorB))
447   Завершает вызов без значения
450 Записывает в ColorB значение InColor
451 Вызывает OnMaterialParameterUpdated()
```

<a id="sym-846518"></a>

## FAvaShapeParametricMaterial::SetGradientOffset

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/AvaShapeParametricMaterial.cpp, строка 454 · function

```
void FAvaShapeParametricMaterial::SetGradientOffset(float InOffset)
```

AST · строки 454–463

```
456 Если (FMath::IsNearlyEqual(InOffset, GradientOffset))
458   Завершает вызов без значения
461 Записывает в GradientOffset значение InOffset
462 Вызывает OnMaterialParameterUpdated()
```

<a id="sym-846519"></a>

## FAvaShapeParametricMaterial::SetGradientRotation

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/AvaShapeParametricMaterial.cpp, строка 465 · function

```
void FAvaShapeParametricMaterial::SetGradientRotation(float InRotation)
```

AST · строки 465–474

```
467 Если (FMath::IsNearlyEqual(InRotation, GradientRotation))
469   Завершает вызов без значения
472 Записывает в GradientRotation значение InRotation
473 Вызывает OnMaterialParameterUpdated()
```

<a id="sym-846520"></a>

## FAvaShapeParametricMaterial::SetUseUnlitMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/AvaShapeParametricMaterial.cpp, строка 476 · function

```
void FAvaShapeParametricMaterial::SetUseUnlitMaterial(bool bInUse)
```

AST · строки 476–485

```
478 Если (bInUse == bUseUnlitMaterial)
480   Завершает вызов без значения
483 Записывает в bUseUnlitMaterial значение bInUse
484 Вызывает OnMaterialParameterUpdated()
```

<a id="sym-846521"></a>

## UAvaShapeMeshFunctions::SetRectangle

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/AvaShapePrimitiveFunctions.cpp, строка 9 · function

```
UAvaShapeRectangleDynamicMesh * UAvaShapeMeshFunctions::SetRectangle(AAvaShapeActor * ShapeActor,const FVector2D & Size,const FTransform & Transform)
```

AST · строки 9–24

```
14 Объявляет — UAvaShapeRectangleDynamicMesh* Mesh = SetMesh<UAvaShapeRectangleDynamicMesh>(ShapeActor, Transform);
16 Если (!ensure(!Size.IsNearlyZero()))
18   Возвращает nullptr
21 Вызывает Mesh->SetSize2D(Size)
23 Возвращает Mesh
```

<a id="sym-846522"></a>

## UAvaShapeMeshFunctions::SetMesh

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/AvaShapePrimitiveFunctions.cpp, строка 26 · function

```
UAvaShapeDynamicMeshBase * UAvaShapeMeshFunctions::SetMesh(AAvaShapeActor * InShapeActor,const TSubclassOf<UAvaShapeDynamicMeshBase> & InMeshClass,const FTransform & InTransform)
```

AST · строки 26–45

```
31 Если (!ensure(InShapeActor))
33   Возвращает nullptr
36 Объявляет — UAvaShapeDynamicMeshBase* Mesh = NewObject<UAvaShapeDynamicMeshBase>(InShapeActor, InMeshClass);
37 Если (!ensure(Mesh))
39   Возвращает nullptr
42 Вызывает InShapeActor->SetDynamicMesh(Mesh)
44 Возвращает Mesh
```

<a id="sym-846523"></a>

## UAvaShapeSettings::UAvaShapeSettings

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/AvaShapeSettings.cpp, строка 5 · function

```
UAvaShapeSettings::UAvaShapeSettings()
```

AST · строки 5–10

```
6 Инициализирует — : ForceDisableShapeCollision(true)
8 Записывает в CategoryName значение TEXT("Motion Design")
9 Записывает в SectionName значение TEXT("Shapes")
```

<a id="sym-846524"></a>

## UAvaShapeSettings::ShouldForceDisableShapeCollision

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/AvaShapeSettings.cpp, строка 12 · function

```
bool UAvaShapeSettings::ShouldForceDisableShapeCollision() const
```

Возвращает результат ForceDisableShapeCollision.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–15

```
14 Возвращает ForceDisableShapeCollision.load(std::memory_order_relaxed)
```

<a id="sym-846525"></a>

## UAvaShapeSettings::PostInitProperties

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/AvaShapeSettings.cpp, строка 17 · function

```
void UAvaShapeSettings::PostInitProperties()
```

AST · строки 17–21

```
19 Вызывает Super::PostInitProperties()
20 Вызывает ForceDisableShapeCollision.store(bForceDisableShapeCollision, std::memory_order_relaxed)
```

<a id="sym-846526"></a>

## UAvaShapeSettings::PostEditChangeProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/AvaShapeSettings.cpp, строка 24 · function

```
void UAvaShapeSettings::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 24–28

```
26 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
27 Вызывает ForceDisableShapeCollision.store(bForceDisableShapeCollision, std::memory_order_relaxed)
```

<a id="sym-846527"></a>

## UE::AvaShapes::FindClosestPointOnLine

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/AvaShapesDefs.cpp, строка 9 · function

```
FVector2D UE::AvaShapes::FindClosestPointOnLine(const FVector2D & LineStart,const FVector2D & LineEnd,const FVector2D & TestPoint)
```

AST · строки 9–19

```
11 Объявляет — const FVector2D LineVector = LineEnd - LineStart;
13 Объявляет — const float A = -FVector2D::DotProduct(LineStart - TestPoint, LineVector);
14 Объявляет — const float B = LineVector.SizeSquared();
15 Объявляет — const float T = FMath::Clamp<float>(A / B, 0.0f, 1.0f);
18 Возвращает LineStart + T * LineVector
```

<a id="sym-846528"></a>

## UE::AvaShapes::TransformMeshUVs

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/AvaShapesDefs.cpp, строка 21 · function

```
bool UE::AvaShapes::TransformMeshUVs(UE::Geometry::FDynamicMesh3 & InEditMesh,const TArray<int32> & UVIds,const FAvaShapeMaterialUVParameters & InParams,const FVector2D & InShapeSize,const FVector2D & InUVOffset,const float InUVFixRotation)
```

AST · строки 21–75

```
25 Объявляет — using namespace UE::Geometry;
27 Если (!InEditMesh.HasAttributes() || UVIds.IsEmpty())
29   Возвращает false
32 Объявляет — FVector2D ShapeScale(1, 1);
34 Если (InParams.GetMode() == EAvaShapeUVMode::Uniform)
36   Если (InShapeSize.X > InShapeSize.Y)
38     Записывает в ShapeScale.Y значение InShapeSize.Y / InShapeSize.X
39     Записывает в ShapeScale.X значение 1
41   Иначе
43     Записывает в ShapeScale.X значение InShapeSize.X / InShapeSize.Y
44     Записывает в ShapeScale.Y значение 1
47 Обновляет ShapeScale операцией *= с InParams.GetScale()
48 Объявляет — const float Rotation = InParams.GetRotation() + InUVFixRotation;
49 Объявляет — FDynamicMeshUVOverlay* UVOverlay = InEditMesh.Attributes()->GetUVLayer(0);
50 Объявляет — const FVector2f UseScaleOrigin(0, 0);
51 Объявляет — const FMatrix2f RotationMat = FMatrix2f::RotationDeg(Rotation);
53 Объявляет — const FVector2D FinalAnchor = InParams.GetAnchor().GetRotated(-InUVFixRotation);
54 Объявляет — const FVector2f UseRotateOrigin(FinalAnchor);
55 Цикл — for (int32 Idx = 0; Idx < UVIds.Num(); Idx++)
57   Объявляет — const int32 VId = UVIds[Idx];
58   Если (UVOverlay->IsElement(VId))
60     Объявляет — FVector2f UV(0);
61     Записывает в UV значение UVOverlay->GetElement(VId)
63     Обновляет UV.X операцией *= с InParams.GetFlipVertical() ? -1 : 1
64     Обновляет UV.Y операцией *= с InParams.GetFlipHorizontal() ? -1 : 1
66     Записывает в UV значение ((UV - UseScaleOrigin) * static_cast<FVector2f>(ShapeScale) + UseScaleOrigin)
68     Записывает в UV значение (UV + static_cast<FVector2f>(InParams.GetOffset())) + static_cast<FVector2f>(InUVOffset)
70     Записывает в UV значение (RotationMat * (UV - UseRotateOrigin) + UseRotateOrigin)
71     Вызывает UVOverlay->SetElement(VId, UV)
74 Возвращает true
```

<a id="sym-846529"></a>

## IMPLEMENT_MODULE

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/AvaShapesModule.cpp, строка 9 · function

```
IMPLEMENT_MODULE(FAvaShapesModule,AvalancheShapes)
```

Границы Ctags · строки 9–21

```
13 Объявляет — UE::Ava::FMaterialBridgeRegistry& MaterialBridgeRegistry = UE::Ava::FMaterialBridgeRegistry::GetMutable();
15 Объявляет — constexpr uint32 DefaultPriority = 0;
16 Вызывает MaterialBridgeRegistry.Register<UE::Ava::FShapeMaterialBridge>(DefaultPriority)
19 Объявляет — constexpr uint32 HigherPriority = 100;
20 Вызывает MaterialBridgeRegistry.Register<UE::Ava::FShapeMeshComponentMaterialBridge>(HigherPriority)
```

<a id="sym-846530"></a>

## FAvaShapesModule::StartupModule

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/AvaShapesModule.h, строка 11 · prototype

```
void FAvaShapesModule::StartupModule()
```

Комментарий исходника

```
~ Begin IModuleInterface
```

<a id="sym-846531"></a>

## UAvaShape2DArrowDynamicMesh::SetRatioArrowLine

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShape2DArrowDynMesh.cpp, строка 9 · function

```
void UAvaShape2DArrowDynamicMesh::SetRatioArrowLine(float InRatio)
```

AST · строки 9–23

```
11 Если (RatioArrowLine == InRatio)
13   Завершает вызов без значения
16 Если (InRatio < 0.01f || InRatio > 1.f)
18   Завершает вызов без значения
21 Записывает в RatioArrowLine значение InRatio
22 Вызывает OnRatioArrowLineChanged()
```

<a id="sym-846532"></a>

## UAvaShape2DArrowDynamicMesh::SetRatioLineHeight

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShape2DArrowDynMesh.cpp, строка 25 · function

```
void UAvaShape2DArrowDynamicMesh::SetRatioLineHeight(float InRatio)
```

AST · строки 25–39

```
27 Если (RatioLineHeight == InRatio)
29   Завершает вызов без значения
32 Если (InRatio < 0.01f || InRatio > 1.f)
34   Завершает вызов без значения
37 Записывает в RatioLineHeight значение InRatio
38 Вызывает OnRatioLineHeightChanged()
```

<a id="sym-846533"></a>

## UAvaShape2DArrowDynamicMesh::SetRatioArrowY

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShape2DArrowDynMesh.cpp, строка 41 · function

```
void UAvaShape2DArrowDynamicMesh::SetRatioArrowY(float InRatio)
```

AST · строки 41–55

```
43 Если (RatioArrowY == InRatio)
45   Завершает вызов без значения
48 Если (InRatio < 0.01f || InRatio > 1.f)
50   Завершает вызов без значения
53 Записывает в RatioArrowY значение InRatio
54 Вызывает OnRatioArrowYChanged()
```

<a id="sym-846534"></a>

## UAvaShape2DArrowDynamicMesh::SetRatioLineY

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShape2DArrowDynMesh.cpp, строка 57 · function

```
void UAvaShape2DArrowDynamicMesh::SetRatioLineY(float InRatio)
```

AST · строки 57–71

```
59 Если (RatioLineY == InRatio)
61   Завершает вызов без значения
64 Если (InRatio < 0.01f || InRatio > 1.f)
66   Завершает вызов без значения
69 Записывает в RatioLineY значение InRatio
70 Вызывает OnRatioLineYChanged()
```

<a id="sym-846535"></a>

## UAvaShape2DArrowDynamicMesh::SetBothSideArrows

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShape2DArrowDynMesh.cpp, строка 73 · function

```
void UAvaShape2DArrowDynamicMesh::SetBothSideArrows(bool bBothSide)
```

AST · строки 73–82

```
75 Если (bBothSideArrows == bBothSide)
77   Завершает вызов без значения
80 Записывает в bBothSideArrows значение bBothSide
81 Вызывает OnBothSideArrowsChanged()
```

<a id="sym-846536"></a>

## UAvaShape2DArrowDynamicMesh::PostEditChangeProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShape2DArrowDynMesh.cpp, строка 85 · function

```
void UAvaShape2DArrowDynamicMesh::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 85–115

```
87 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
89 Объявляет — static FName RatioArrowLineName = GET_MEMBER_NAME_CHECKED(UAvaShape2DArrowDynamicMesh, RatioArrowLine);
90 Объявляет — static FName RatioLineHeightName = GET_MEMBER_NAME_CHECKED(UAvaShape2DArrowDynamicMesh, RatioLineHeight);
91 Объявляет — static FName RatioArrowYName = GET_MEMBER_NAME_CHECKED(UAvaShape2DArrowDynamicMesh, RatioArrowY);
92 Объявляет — static FName RatioLineYName = GET_MEMBER_NAME_CHECKED(UAvaShape2DArrowDynamicMesh, RatioLineY);
93 Объявляет — static FName BothSideArrowsName = GET_MEMBER_NAME_CHECKED(UAvaShape2DArrowDynamicMesh, bBothSideArrows);
95 Если (PropertyChangedEvent.MemberProperty->GetFName() == RatioArrowLineName)
97   Вызывает OnRatioArrowLineChanged()
99 Иначе
99   Если (PropertyChangedEvent.MemberProperty->GetFName() == RatioLineHeightName)
101     Вызывает OnRatioLineHeightChanged()
103   Иначе
103     Если (PropertyChangedEvent.MemberProperty->GetFName() == BothSideArrowsName)
105       Вызывает OnBothSideArrowsChanged()
107     Иначе
107       Если (PropertyChangedEvent.MemberProperty->GetFName() == RatioArrowYName)
109         Вызывает OnRatioArrowYChanged()
111       Иначе
111         Если (PropertyChangedEvent.MemberProperty->GetFName() == RatioLineYName)
113           Вызывает OnRatioLineYChanged()
```

<a id="sym-846537"></a>

## UAvaShape2DArrowDynamicMesh::OnRatioArrowLineChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShape2DArrowDynMesh.cpp, строка 118 · function

```
void UAvaShape2DArrowDynamicMesh::OnRatioArrowLineChanged()
```

Передаёт управление MarkAllMeshesDirty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 118–121

```
120 Вызывает MarkAllMeshesDirty()
```

<a id="sym-846538"></a>

## UAvaShape2DArrowDynamicMesh::OnRatioLineHeightChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShape2DArrowDynMesh.cpp, строка 123 · function

```
void UAvaShape2DArrowDynamicMesh::OnRatioLineHeightChanged()
```

Передаёт управление MarkAllMeshesDirty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 123–126

```
125 Вызывает MarkAllMeshesDirty()
```

<a id="sym-846539"></a>

## UAvaShape2DArrowDynamicMesh::OnBothSideArrowsChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShape2DArrowDynMesh.cpp, строка 128 · function

```
void UAvaShape2DArrowDynamicMesh::OnBothSideArrowsChanged()
```

Передаёт управление MarkAllMeshesDirty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 128–131

```
130 Вызывает MarkAllMeshesDirty()
```

<a id="sym-846540"></a>

## UAvaShape2DArrowDynamicMesh::OnRatioArrowYChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShape2DArrowDynMesh.cpp, строка 133 · function

```
void UAvaShape2DArrowDynamicMesh::OnRatioArrowYChanged()
```

Передаёт управление MarkAllMeshesDirty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 133–136

```
135 Вызывает MarkAllMeshesDirty()
```

<a id="sym-846541"></a>

## UAvaShape2DArrowDynamicMesh::OnRatioLineYChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShape2DArrowDynMesh.cpp, строка 138 · function

```
void UAvaShape2DArrowDynamicMesh::OnRatioLineYChanged()
```

Передаёт управление MarkAllMeshesDirty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 138–141

```
140 Вызывает MarkAllMeshesDirty()
```

<a id="sym-846542"></a>

## UAvaShape2DArrowDynamicMesh::IsMeshVisible

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShape2DArrowDynMesh.cpp, строка 143 · function

```
bool UAvaShape2DArrowDynamicMesh::IsMeshVisible(int32 MeshIndex)
```

AST · строки 143–152

```
145 Выбор ветви — switch (MeshIndex)
147   Ветка MESH_INDEX_PRIMARY
148     Возвращает RatioArrowLine > UE_KINDA_SMALL_NUMBER || RatioLineHeight > UE_KINDA_SMALL_NUMBER
149   Ветка default
150     Возвращает true
```

<a id="sym-846543"></a>

## UAvaShape2DArrowDynamicMesh::CreateMesh

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShape2DArrowDynMesh.cpp, строка 154 · function

```
bool UAvaShape2DArrowDynamicMesh::CreateMesh(FAvaShapeMesh & InMesh)
```

AST · строки 154–208

```
156 Если (InMesh.GetMeshIndex() == MESH_INDEX_PRIMARY)
160   Объявляет — const float BothSideRatio = bBothSideArrows ? 0.5f : 1.f;
162   Объявляет — const float RatioArrow = RatioArrowLine * BothSideRatio;
163   Объявляет — const float RatioLine = 1.f - RatioArrowLine;
165   Объявляет — const float SXArrow = Size2D.X - (Size2D.X * RatioArrow);
166   Объявляет — const float WXArrow = Size2D.X - SXArrow;
168   Объявляет — const float HYArrow = Size2D.Y * RatioArrowY;
170   Если (RatioArrow > 0.f)
172     Вызывает AddVertexRaw(InMesh, FVector2D(SXArrow, Size2D.Y))
173     Вызывает AddVertexRaw(InMesh, FVector2D(SXArrow, 0))
174     Вызывает AddVertexRaw(InMesh, FVector2D(SXArrow + WXArrow, HYArrow))
178   Если (RatioLine > 0.f)
180     Объявляет — const float SXLine = bBothSideArrows ? WXArrow : 0;
181     Объявляет — const float WXLine = Size2D.X * RatioLine;
183     Объявляет — const float WYLine = (Size2D.Y * RatioLineHeight);
184     Объявляет — const float SYLine = FMath::Clamp((RatioLineY * Size2D.Y) - WYLine / 2, 0, Size2D.Y - WYLine);
186     Объявляет — const FAvaShapeCachedVertex2D P1 = CacheVertexCreate(InMesh, FVector2D(SXLine + WXLine, SYLine + WYLine));
187     Объявляет — const FAvaShapeCachedVertex2D P2 = CacheVertexCreate(InMesh, FVector2D(SXLine, SYLine));
189     Вызывает AddVertexRaw(InMesh, FVector2D(SXLine, SYLine + WYLine))
190     Вызывает AddVertexRaw(InMesh, P2)
191     Вызывает AddVertexRaw(InMesh, P1)
193     Вызывает AddVertexRaw(InMesh, P1)
194     Вызывает AddVertexRaw(InMesh, P2)
195     Вызывает AddVertexRaw(InMesh, FVector2D(SXLine + WXLine, SYLine))
198   Если (RatioArrow > 0.f && bBothSideArrows)
201     Вызывает AddVertexRaw(InMesh, FVector2D(WXArrow, Size2D.Y))
202     Вызывает AddVertexRaw(InMesh, FVector2D(0, HYArrow))
203     Вызывает AddVertexRaw(InMesh, FVector2D(WXArrow, 0))
207 Возвращает Super::CreateMesh(InMesh)
```

<a id="sym-846544"></a>

## UAvaShape2DArrowDynamicMesh::CanUpdateMeshInAnyThread

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShape2DArrowDynMesh.cpp, строка 210 · function

```
bool UAvaShape2DArrowDynamicMesh::CanUpdateMeshInAnyThread() const
```

AST · строки 210–213

```
212 Возвращает GetClass() == UAvaShape2DArrowDynamicMesh::StaticClass()
```

<a id="sym-846545"></a>

## UAvaShape2DDynMeshBase::SetSize3D

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShape2DDynMeshBase.cpp, строка 12 · function

```
void UAvaShape2DDynMeshBase::SetSize3D(const FVector & InSize)
```

Передаёт управление SetSize2D с аргументами {InSize.Y, InSize.Z}. Сам вызов записан как отдельная инструкция.

AST · строки 12–15

```
14 Вызывает SetSize2D({InSize.Y, InSize.Z})
```

<a id="sym-846546"></a>

## UAvaShape2DDynMeshBase::PostLoad

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShape2DDynMeshBase.cpp, строка 17 · function

```
void UAvaShape2DDynMeshBase::PostLoad()
```

AST · строки 17–25

```
19 Вызывает Super::PostLoad()
21 Записывает в Size3D.Y значение Size2D.X
22 Записывает в Size3D.Z значение Size2D.Y
24 Записывает в PreEditSize2D значение Size2D
```

<a id="sym-846547"></a>

## UAvaShape2DDynMeshBase::AddVertexRaw

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShape2DDynMeshBase.cpp, строка 27 · function

```
int32 UAvaShape2DDynMeshBase::AddVertexRaw(FAvaShapeMesh & InMesh,const FVector2D & Location,bool bForceNew)
```

AST · строки 27–33

```
29 Объявляет — int32 VertexIndex = CacheVertex(InMesh, Location, bForceNew);
30 Вызывает InMesh.EnqueueTriangleIndex(VertexIndex)
32 Возвращает VertexIndex
```

<a id="sym-846548"></a>

## UAvaShape2DDynMeshBase::AddVertexCreate

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShape2DDynMeshBase.cpp, строка 35 · function

```
FAvaShapeCachedVertex2D UAvaShape2DDynMeshBase::AddVertexCreate(FAvaShapeMesh & InMesh,const FVector2D & Location,bool bForceNew)
```

AST · строки 35–38

```
37 Возвращает { Location, AddVertexRaw(InMesh, Location, bForceNew) }
```

<a id="sym-846549"></a>

## UAvaShape2DDynMeshBase::AddVertex

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShape2DDynMeshBase.cpp, строка 40 · function

```
bool UAvaShape2DDynMeshBase::AddVertex(FAvaShapeMesh & InMesh,const FAvaShapeCachedVertex2D & Vertex,bool bForceNew)
```

AST · строки 40–50

```
42 Если (Vertex.HasIndex())
44   Возвращает AddVertex(InMesh, Vertex.Index)
47 Записывает в const_cast<FAvaShapeCachedVertex2D*>(&Vertex)->Index значение AddVertexRaw(InMesh, Vertex.Location, bForceNew)
49 Возвращает Vertex.HasIndex()
```

<a id="sym-846550"></a>

## UAvaShape2DDynMeshBase::AddVertex

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShape2DDynMeshBase.cpp, строка 52 · function

```
bool UAvaShape2DDynMeshBase::AddVertex(FAvaShapeMesh & InMesh,int32 VertexIndex)
```

AST · строки 52–62

```
54 Если (!InMesh.Vertices.IsValidIndex(VertexIndex))
56   Возвращает false
59 Вызывает InMesh.EnqueueTriangleIndex(VertexIndex)
61 Возвращает true
```

<a id="sym-846551"></a>

## UAvaShape2DDynMeshBase::CacheVertex

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShape2DDynMeshBase.cpp, строка 64 · function

```
int32 UAvaShape2DDynMeshBase::CacheVertex(FAvaShapeMesh & InMesh,const FVector2D & Location,bool bForceNew)
```

AST · строки 64–93

```
68 Объявляет — static const FVector Normal(-1.f, 0.f, 0.f);
70 Объявляет — FVector ToAdd = { 0.f, Location.X, Location.Y };
73 Если (!bDoNotRecenterVertices)
75   Обновляет ToAdd.Y операцией -= с Size2D.X / 2.f
76   Обновляет ToAdd.Z операцией -= с Size2D.Y / 2.f
79 Объявляет — int32 VertexIndex = INDEX_NONE;
81 Если (!bForceNew)
83   Записывает в VertexIndex значение InMesh.Vertices.Find(ToAdd)
86 Если (VertexIndex == INDEX_NONE)
88   Записывает в VertexIndex значение InMesh.Vertices.Add(ToAdd)
89   Вызывает InMesh.Normals.Add(Normal)
92 Возвращает VertexIndex
```

<a id="sym-846552"></a>

## UAvaShape2DDynMeshBase::CacheVertex

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShape2DDynMeshBase.cpp, строка 95 · function

```
bool UAvaShape2DDynMeshBase::CacheVertex(FAvaShapeMesh & InMesh,const FAvaShapeCachedVertex2D & Vertex,bool bForceNew)
```

AST · строки 95–105

```
97 Если (Vertex.HasIndex())
99   Возвращает true
102 Записывает в const_cast<FAvaShapeCachedVertex2D*>(&Vertex)->Index значение CacheVertex(InMesh, Vertex.Location, bForceNew)
104 Возвращает Vertex.HasIndex()
```

<a id="sym-846553"></a>

## UAvaShape2DDynMeshBase::CacheVertexCreate

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShape2DDynMeshBase.cpp, строка 107 · function

```
FAvaShapeCachedVertex2D UAvaShape2DDynMeshBase::CacheVertexCreate(FAvaShapeMesh & InMesh,const FVector2D & Location,bool bForceNew)
```

AST · строки 107–110

```
109 Возвращает { Location, CacheVertex(InMesh, Location, bForceNew) }
```

<a id="sym-846554"></a>

## UAvaShape2DDynMeshBase::AddTriangle

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShape2DDynMeshBase.cpp, строка 112 · function

```
void UAvaShape2DDynMeshBase::AddTriangle(FAvaShapeMesh & InMesh,const FAvaShapeCachedVertex2D & A,const FAvaShapeCachedVertex2D & B,const FAvaShapeCachedVertex2D & C)
```

AST · строки 112–118

```
114 Вызывает CacheVertex(InMesh, A)
115 Вызывает CacheVertex(InMesh, B)
116 Вызывает CacheVertex(InMesh, C)
117 Вызывает AddTriangle(InMesh, A.Index, B.Index, C.Index)
```

<a id="sym-846555"></a>

## UAvaShape2DDynMeshBase::AddTriangle

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShape2DDynMeshBase.cpp, строка 120 · function

```
void UAvaShape2DDynMeshBase::AddTriangle(FAvaShapeMesh & InMesh,int32 A,int32 B,int32 C)
```

Передаёт управление InMesh.AddTriangle с аргументами A, B, C. Сам вызов записан как отдельная инструкция.

AST · строки 120–123

```
122 Вызывает InMesh.AddTriangle(A, B, C)
```

<a id="sym-846556"></a>

## UAvaShape2DDynMeshBase::CreateMesh

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShape2DDynMeshBase.cpp, строка 125 · function

```
bool UAvaShape2DDynMeshBase::CreateMesh(FAvaShapeMesh & InMesh)
```

AST · строки 125–130

```
127 Вызывает LocalSnapPoints.Empty()
129 Возвращает Super::CreateMesh(InMesh)
```

<a id="sym-846557"></a>

## UAvaShape2DDynMeshBase::SetPixelSize2D

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShape2DDynMeshBase.cpp, строка 132 · function

```
void UAvaShape2DDynMeshBase::SetPixelSize2D(const FVector2D & InPixelSize2D)
```

AST · строки 132–151

```
134 Если (!bAllowEditSize)
136   Завершает вызов без значения
139 Если (PixelSize2D == InPixelSize2D)
141   Завершает вызов без значения
144 Если (InPixelSize2D.GetMin() < UAvaShapeDynamicMeshBase::MinSizeValue)
146   Завершает вызов без значения
149 Записывает в PixelSize2D значение InPixelSize2D
150 Вызывает OnPixelSizeChanged()
```

<a id="sym-846558"></a>

## UAvaShape2DDynMeshBase::SetSize2D

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShape2DDynMeshBase.cpp, строка 154 · function

```
void UAvaShape2DDynMeshBase::SetSize2D(const FVector2D & InSize2D)
```

AST · строки 154–169

```
156 Если (!bAllowEditSize)
158   Завершает вызов без значения
161 Объявляет — const FVector2D NewSize = FVector2D::Max(FVector2D(UAvaShapeDynamicMeshBase::MinSizeValue), InSize2D);
162 Если (Size2D.Equals(NewSize))
164   Завершает вызов без значения
167 Записывает в Size2D значение NewSize
168 Вызывает OnSizeChanged()
```

<a id="sym-846559"></a>

## UAvaShape2DDynMeshBase::OnRegisteredMeshes

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShape2DDynMeshBase.cpp, строка 171 · function

```
void UAvaShape2DDynMeshBase::OnRegisteredMeshes()
```

AST · строки 171–177

```
173 Вызывает Super::OnRegisteredMeshes()
175 Записывает в PixelSize2D значение Size2D
176 Записывает в PreEditSize2D значение Size2D
```

<a id="sym-846560"></a>

## UAvaShape2DDynMeshBase::OnPixelSizeChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShape2DDynMeshBase.cpp, строка 179 · function

```
void UAvaShape2DDynMeshBase::OnPixelSizeChanged()
```

Передаёт управление SetSize2D с аргументами PixelSize2D. Сам вызов записан как отдельная инструкция.

AST · строки 179–182

```
181 Вызывает SetSize2D(PixelSize2D)
```

<a id="sym-846561"></a>

## UAvaShape2DDynMeshBase::OnScaledSizeChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShape2DDynMeshBase.cpp, строка 184 · function

```
void UAvaShape2DDynMeshBase::OnScaledSizeChanged()
```

AST · строки 184–190

```
186 Если (GetShapeMeshComponent())
188   Вызывает GetShapeMeshComponent()->SetRelativeScale3D({1.f, UniformScaledSize, UniformScaledSize})
```

<a id="sym-846562"></a>

## UAvaShape2DDynMeshBase::OnSizeChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShape2DDynMeshBase.cpp, строка 192 · function

```
void UAvaShape2DDynMeshBase::OnSizeChanged()
```

AST · строки 192–215

```
194 Записывает в Size2D значение FVector2D::Max(Size2D, UAvaShapeDynamicMeshBase::MinSize2D)
196 Записывает в PixelSize2D значение Size2D
198 Если (Size2D.Equals(PreEditSize2D))
200   Завершает вызов без значения
203 Если (PreEditSize2D.IsZero())
205   Записывает в PreEditSize2D значение Size2D
208 Записывает в Size3D.Y значение Size2D.X
209 Записывает в Size3D.Z значение Size2D.Y
211 Объявляет — const FVector2D Scale = Size2D / PreEditSize2D;
212 Записывает в PreEditSize2D значение Size2D
214 Вызывает ScaleVertices(Scale)
```

<a id="sym-846563"></a>

## UAvaShape2DDynMeshBase::CreateUVs

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShape2DDynMeshBase.cpp, строка 217 · function

```
bool UAvaShape2DDynMeshBase::CreateUVs(FAvaShapeMesh & InMesh,FAvaShapeMaterialUVParameters & InParams)
```

AST · строки 217–225

```
219 Если (InMesh.GetMeshIndex() == MESH_INDEX_PRIMARY)
221   Возвращает ApplyUVsPlanarProjection(InMesh, FRotator(0, 90, 90), Size2D) && ApplyUVsTransform(InMesh, InParams, Size2D, FVector2D(0.5, 0.5), 0.f)
224 Возвращает Super::CreateUVs(InMesh, InParams)
```

<a id="sym-846564"></a>

## UAvaShape2DDynMeshBase::GetBounds

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShape2DDynMeshBase.cpp, строка 227 · function

```
void UAvaShape2DDynMeshBase::GetBounds(FVector & Origin,FVector & BoxExtent,FVector & Pivot) const
```

AST · строки 227–233

```
229 Вызывает GetShapeActor()->GetActorBounds(false, Origin, BoxExtent, false)
232 Записывает в Pivot значение FVector(-BoxExtent.X, 0, 0)
```

<a id="sym-846565"></a>

## UAvaShape2DDynMeshBase::PostEditChangeProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShape2DDynMeshBase.cpp, строка 236 · function

```
void UAvaShape2DDynMeshBase::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 236–251

```
238 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
240 Объявляет — static const FName SizeName = GET_MEMBER_NAME_CHECKED(UAvaShape2DDynMeshBase, Size2D);
241 Объявляет — static const FName PixelSizeName = GET_MEMBER_NAME_CHECKED(UAvaShape2DDynMeshBase, PixelSize2D);
243 Если (PropertyChangedEvent.MemberProperty->GetFName() == SizeName)
245   Вызывает OnSizeChanged()
247 Иначе
247   Если (PropertyChangedEvent.MemberProperty->GetFName() == PixelSizeName)
249     Вызывает OnPixelSizeChanged()
```

<a id="sym-846566"></a>

## UAvaShape3DDynMeshBase::AddVertexRaw

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShape3DDynMeshBase.cpp, строка 8 · function

```
int32 UAvaShape3DDynMeshBase::AddVertexRaw(FAvaShapeMesh & InMesh,const FVector & Location,const FVector & Normal,bool bAddToTriangle)
```

AST · строки 8–19

```
10 Объявляет — int32 VertexIndex = InMesh.Vertices.Add(Location);
11 Вызывает InMesh.Normals.Add(Normal)
13 Если (VertexIndex != INDEX_NONE && bAddToTriangle)
15   Вызывает InMesh.EnqueueTriangleIndex(VertexIndex)
18 Возвращает VertexIndex
```

<a id="sym-846567"></a>

## UAvaShape3DDynMeshBase::AddVertex

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShape3DDynMeshBase.cpp, строка 21 · function

```
bool UAvaShape3DDynMeshBase::AddVertex(FAvaShapeMesh & InMesh,const FAvaShapeCachedVertex3D & Vertex)
```

AST · строки 21–31

```
23 Если (Vertex.HasIndex())
25   Возвращает AddVertex(InMesh, Vertex.Index)
28 Записывает в const_cast<FAvaShapeCachedVertex3D*>(&Vertex)->Index значение AddVertexRaw(InMesh, Vertex.Location, Vertex.Normal, true)
30 Возвращает Vertex.HasIndex()
```

<a id="sym-846568"></a>

## UAvaShape3DDynMeshBase::AddVertex

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShape3DDynMeshBase.cpp, строка 33 · function

```
bool UAvaShape3DDynMeshBase::AddVertex(FAvaShapeMesh & InMesh,int32 VertexIndex)
```

AST · строки 33–43

```
35 Если (!InMesh.Vertices.IsValidIndex(VertexIndex))
37   Возвращает false
40 Вызывает InMesh.EnqueueTriangleIndex(VertexIndex)
42 Возвращает true
```

<a id="sym-846569"></a>

## UAvaShape3DDynMeshBase::CacheVertexCreate

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShape3DDynMeshBase.cpp, строка 45 · function

```
FAvaShapeCachedVertex3D UAvaShape3DDynMeshBase::CacheVertexCreate(FAvaShapeMesh & InMesh,const FVector & Location,const FVector & Normal,bool bAddToTriangle)
```

AST · строки 45–49

```
48 Возвращает { Location, Normal, FVector2D(0,0), AddVertexRaw(InMesh, Location, Normal, bAddToTriangle)}
```

<a id="sym-846570"></a>

## UAvaShape3DDynMeshBase::CacheVertex

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShape3DDynMeshBase.cpp, строка 51 · function

```
bool UAvaShape3DDynMeshBase::CacheVertex(FAvaShapeMesh & InMesh,const FAvaShapeCachedVertex3D & Vertex,bool bAddToTriangle)
```

AST · строки 51–62

```
54 Если (Vertex.HasIndex())
56   Возвращает true
59 Записывает в const_cast<FAvaShapeCachedVertex3D*>(&Vertex)->Index значение AddVertexRaw(InMesh, Vertex.Location, Vertex.Normal, bAddToTriangle)
61 Возвращает Vertex.HasIndex()
```

<a id="sym-846571"></a>

## UAvaShape3DDynMeshBase::AddTriangle

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShape3DDynMeshBase.cpp, строка 64 · function

```
void UAvaShape3DDynMeshBase::AddTriangle(FAvaShapeMesh & InMesh,const FAvaShapeCachedVertex3D & A,const FAvaShapeCachedVertex3D & B,const FAvaShapeCachedVertex3D & C)
```

AST · строки 64–71

```
67 Если (CacheVertex(InMesh, A) && CacheVertex(InMesh, B) && CacheVertex(InMesh, C))
69   Вызывает AddTriangle(InMesh, A.Index, B.Index, C.Index)
```

<a id="sym-846572"></a>

## UAvaShape3DDynMeshBase::AddTriangle

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShape3DDynMeshBase.cpp, строка 73 · function

```
void UAvaShape3DDynMeshBase::AddTriangle(FAvaShapeMesh & InMesh,int32 A,int32 B,int32 C)
```

AST · строки 73–79

```
75 Если (InMesh.Vertices.IsValidIndex(A) && InMesh.Vertices.IsValidIndex(B) && InMesh.Vertices.IsValidIndex(C))
77   Вызывает InMesh.AddTriangle(A, B, C)
```

<a id="sym-846573"></a>

## UAvaShape3DDynMeshBase::GetBounds

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShape3DDynMeshBase.cpp, строка 81 · function

```
void UAvaShape3DDynMeshBase::GetBounds(FVector & Origin,FVector & BoxExtent,FVector & Pivot) const
```

AST · строки 81–87

```
83 Вызывает GetShapeActor()->GetActorBounds(false, Origin, BoxExtent, false)
86 Записывает в Pivot значение FVector(0, 0, 0)
```

<a id="sym-846574"></a>

## UAvaShape3DDynMeshBase::PostLoad

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShape3DDynMeshBase.cpp, строка 89 · function

```
void UAvaShape3DDynMeshBase::PostLoad()
```

AST · строки 89–94

```
91 Вызывает Super::PostLoad()
93 Записывает в PreEditSize3D значение Size3D
```

<a id="sym-846575"></a>

## UAvaShape3DDynMeshBase::SetPixelSize3D

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShape3DDynMeshBase.cpp, строка 96 · function

```
void UAvaShape3DDynMeshBase::SetPixelSize3D(const FVector & InPixelSize)
```

AST · строки 96–115

```
98 Если (!bAllowEditSize)
100   Завершает вызов без значения
103 Если (PixelSize3D == InPixelSize)
105   Завершает вызов без значения
108 Если (InPixelSize.GetMin() < UAvaShapeDynamicMeshBase::MinSizeValue)
110   Завершает вызов без значения
113 Записывает в PixelSize3D значение InPixelSize
114 Вызывает OnPixelSizeChanged()
```

<a id="sym-846576"></a>

## UAvaShape3DDynMeshBase::SetSize3D

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShape3DDynMeshBase.cpp, строка 117 · function

```
void UAvaShape3DDynMeshBase::SetSize3D(const FVector & InSize)
```

AST · строки 117–132

```
119 Если (!bAllowEditSize)
121   Завершает вызов без значения
124 Объявляет — const FVector NewSize = FVector::Max(FVector(UAvaShapeDynamicMeshBase::MinSizeValue), InSize);
125 Если (Size3D.Equals(NewSize))
127   Завершает вызов без значения
130 Записывает в Size3D значение NewSize
131 Вызывает OnSizeChanged()
```

<a id="sym-846577"></a>

## UAvaShape3DDynMeshBase::OnRegisteredMeshes

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShape3DDynMeshBase.cpp, строка 134 · function

```
void UAvaShape3DDynMeshBase::OnRegisteredMeshes()
```

AST · строки 134–140

```
136 Вызывает Super::OnRegisteredMeshes()
138 Записывает в PixelSize3D значение Size3D
139 Записывает в PreEditSize3D значение Size3D
```

<a id="sym-846578"></a>

## UAvaShape3DDynMeshBase::OnPixelSizeChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShape3DDynMeshBase.cpp, строка 142 · function

```
void UAvaShape3DDynMeshBase::OnPixelSizeChanged()
```

Передаёт управление SetSize3D с аргументами PixelSize3D. Сам вызов записан как отдельная инструкция.

AST · строки 142–145

```
144 Вызывает SetSize3D(PixelSize3D)
```

<a id="sym-846579"></a>

## UAvaShape3DDynMeshBase::OnSizeChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShape3DDynMeshBase.cpp, строка 147 · function

```
void UAvaShape3DDynMeshBase::OnSizeChanged()
```

AST · строки 147–167

```
149 Записывает в Size3D значение FVector::Max(Size3D, UAvaShapeDynamicMeshBase::MinSize3D)
151 Записывает в PixelSize3D значение Size3D
153 Если (Size3D == PreEditSize3D)
155   Завершает вызов без значения
158 Если (PreEditSize3D.IsZero())
160   Записывает в PreEditSize3D значение Size3D
163 Объявляет — const FVector Scale = Size3D / PreEditSize3D;
164 Записывает в PreEditSize3D значение Size3D
166 Вызывает ScaleVertices(Scale)
```

<a id="sym-846580"></a>

## UAvaShape3DDynMeshBase::OnScaledSizeChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShape3DDynMeshBase.cpp, строка 169 · function

```
void UAvaShape3DDynMeshBase::OnScaledSizeChanged()
```

AST · строки 169–175

```
171 Если (GetShapeMeshComponent())
173   Вызывает GetShapeMeshComponent()->SetRelativeScale3D({UniformScaledSize, UniformScaledSize, UniformScaledSize})
```

<a id="sym-846581"></a>

## UAvaShape3DDynMeshBase::PostEditChangeProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShape3DDynMeshBase.cpp, строка 178 · function

```
void UAvaShape3DDynMeshBase::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 178–193

```
180 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
182 Объявляет — static const FName SizeName = GET_MEMBER_NAME_CHECKED(UAvaShape3DDynMeshBase, Size3D);
183 Объявляет — static const FName PixelSizeName = GET_MEMBER_NAME_CHECKED(UAvaShape3DDynMeshBase, PixelSize3D);
185 Если (PropertyChangedEvent.MemberProperty->GetFName() == SizeName)
187   Вызывает OnSizeChanged()
189 Иначе
189   Если (PropertyChangedEvent.MemberProperty->GetFName() == PixelSizeName)
191     Вызывает OnPixelSizeChanged()
```

<a id="sym-846582"></a>

## UAvaShapeChevronDynamicMesh::PostEditChangeProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeChevronDynMesh.cpp, строка 8 · function

```
void UAvaShapeChevronDynamicMesh::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 8–19

```
10 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
12 Объявляет — static FName RatioChevronName = GET_MEMBER_NAME_CHECKED(UAvaShapeChevronDynamicMesh, RatioChevron);
14 Если (PropertyChangedEvent.MemberProperty->GetFName() == RatioChevronName)
16   Вызывает OnRatioChevronChanged()
```

<a id="sym-846583"></a>

## UAvaShapeChevronDynamicMesh::SetRatioChevron

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeChevronDynMesh.cpp, строка 22 · function

```
void UAvaShapeChevronDynamicMesh::SetRatioChevron(float InRatio)
```

AST · строки 22–36

```
24 Если (RatioChevron == InRatio)
26   Завершает вызов без значения
29 Если (InRatio < 0.f || InRatio > 0.99f)
31   Завершает вызов без значения
34 Записывает в RatioChevron значение InRatio
35 Вызывает OnRatioChevronChanged()
```

<a id="sym-846584"></a>

## UAvaShapeChevronDynamicMesh::OnRatioChevronChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeChevronDynMesh.cpp, строка 38 · function

```
void UAvaShapeChevronDynamicMesh::OnRatioChevronChanged()
```

Передаёт управление MarkAllMeshesDirty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 38–41

```
40 Вызывает MarkAllMeshesDirty()
```

<a id="sym-846585"></a>

## UAvaShapeChevronDynamicMesh::IsMeshVisible

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeChevronDynMesh.cpp, строка 43 · function

```
bool UAvaShapeChevronDynamicMesh::IsMeshVisible(int32 MeshIndex)
```

AST · строки 43–52

```
45 Выбор ветви — switch (MeshIndex)
47   Ветка MESH_INDEX_PRIMARY
48     Возвращает RatioChevron > UE_KINDA_SMALL_NUMBER
49   Ветка default
50     Возвращает true
```

<a id="sym-846586"></a>

## UAvaShapeChevronDynamicMesh::CreateMesh

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeChevronDynMesh.cpp, строка 54 · function

```
bool UAvaShapeChevronDynamicMesh::CreateMesh(FAvaShapeMesh & InMesh)
```

AST · строки 54–76

```
56 Если (InMesh.GetMeshIndex() == MESH_INDEX_PRIMARY)
58   Вызывает AddVertexRaw(InMesh, FVector2D(0, 0))
59   Объявляет — int32 BottomCenter = AddVertexRaw(InMesh, FVector2D(Size2D.X * RatioChevron, 0));
60   Объявляет — int32 LeftCenter = AddVertexRaw(InMesh, FVector2D(Size2D.X * (1 - RatioChevron), Size2D.Y / 2));
62   Вызывает AddVertex(InMesh, LeftCenter)
63   Вызывает AddVertex(InMesh, BottomCenter)
64   Объявляет — int32 RightCenter = AddVertexRaw(InMesh, FVector2D(Size2D.X, Size2D.Y / 2));
66   Вызывает AddVertex(InMesh, RightCenter)
67   Объявляет — int32 TopCenter = AddVertexRaw(InMesh, FVector2D(Size2D.X * RatioChevron, Size2D.Y));
68   Вызывает AddVertex(InMesh, LeftCenter)
70   Вызывает AddVertex(InMesh, TopCenter)
71   Вызывает AddVertexRaw(InMesh, FVector2D(0, Size2D.Y))
72   Вызывает AddVertex(InMesh, LeftCenter)
75 Возвращает Super::CreateMesh(InMesh)
```

<a id="sym-846587"></a>

## UAvaShapeChevronDynamicMesh::CanUpdateMeshInAnyThread

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeChevronDynMesh.cpp, строка 78 · function

```
bool UAvaShapeChevronDynamicMesh::CanUpdateMeshInAnyThread() const
```

AST · строки 78–81

```
80 Возвращает GetClass() == UAvaShapeChevronDynamicMesh::StaticClass()
```

<a id="sym-846588"></a>

## UAvaShapeConeDynamicMesh::SetNumSides

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeConeDynMesh.cpp, строка 10 · function

```
void UAvaShapeConeDynamicMesh::SetNumSides(uint8 InNumSides)
```

AST · строки 10–24

```
12 Если (NumSides == InNumSides)
14   Завершает вызов без значения
17 Если (InNumSides < UAvaShapeConeDynamicMesh::MinNumSides || InNumSides > UAvaShapeConeDynamicMesh::MaxNumSides)
19   Завершает вызов без значения
22 Записывает в NumSides значение InNumSides
23 Вызывает OnNumSidesChanged()
```

<a id="sym-846589"></a>

## UAvaShapeConeDynamicMesh::SetTopRadius

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeConeDynMesh.cpp, строка 26 · function

```
void UAvaShapeConeDynamicMesh::SetTopRadius(float InTopRadius)
```

AST · строки 26–40

```
28 Если (TopRadius == InTopRadius)
30   Завершает вызов без значения
33 Если (InTopRadius < 0.f || InTopRadius > 1.f)
35   Завершает вызов без значения
38 Записывает в TopRadius значение InTopRadius
39 Вызывает OnTopRadiusChanged()
```

<a id="sym-846590"></a>

## UAvaShapeConeDynamicMesh::SetAngleDegree

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeConeDynMesh.cpp, строка 42 · function

```
void UAvaShapeConeDynamicMesh::SetAngleDegree(float InDegree)
```

AST · строки 42–56

```
44 Если (AngleDegree == InDegree)
46   Завершает вызов без значения
49 Если (InDegree < 0.f || InDegree > 360.f)
51   Завершает вызов без значения
54 Записывает в AngleDegree значение InDegree
55 Вызывает OnAngleDegreeChanged()
```

<a id="sym-846591"></a>

## UAvaShapeConeDynamicMesh::SetStartDegree

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeConeDynMesh.cpp, строка 58 · function

```
void UAvaShapeConeDynamicMesh::SetStartDegree(float InDegree)
```

AST · строки 58–72

```
60 Если (StartDegree == InDegree)
62   Завершает вызов без значения
65 Если (InDegree < 0.f || InDegree > 360.f)
67   Завершает вызов без значения
70 Записывает в StartDegree значение InDegree
71 Вызывает OnStartDegreeChanged()
```

<a id="sym-846592"></a>

## UAvaShapeConeDynamicMesh::PostEditChangeProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeConeDynMesh.cpp, строка 75 · function

```
void UAvaShapeConeDynamicMesh::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 75–115

```
77 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
79 Объявляет — static FName HeightName = GET_MEMBER_NAME_CHECKED(UAvaShapeConeDynamicMesh, Height);
80 Объявляет — static FName BaseRadiusName = GET_MEMBER_NAME_CHECKED(UAvaShapeConeDynamicMesh, BaseRadius);
81 Объявляет — static FName TopRadiusName = GET_MEMBER_NAME_CHECKED(UAvaShapeConeDynamicMesh, TopRadius);
82 Объявляет — static FName NumSidesName = GET_MEMBER_NAME_CHECKED(UAvaShapeConeDynamicMesh, NumSides);
83 Объявляет — static FName AngleDegreeName = GET_MEMBER_NAME_CHECKED(UAvaShapeConeDynamicMesh, AngleDegree);
84 Объявляет — static FName StartDegreeName = GET_MEMBER_NAME_CHECKED(UAvaShapeConeDynamicMesh, StartDegree);
86 Если (PropertyChangedEvent.MemberProperty->GetFName() == NumSidesName)
88   Вызывает OnNumSidesChanged()
91 Иначе
91   Если (PropertyChangedEvent.MemberProperty->GetFName() == HeightName)
93     Вызывает OnHeightChanged()
96   Иначе
96     Если (PropertyChangedEvent.MemberProperty->GetFName() == BaseRadiusName)
98       Вызывает OnBaseRadiusChanged()
101     Иначе
101       Если (PropertyChangedEvent.MemberProperty->GetFName() == TopRadiusName)
103         Вызывает OnTopRadiusChanged()
106       Иначе
106         Если (PropertyChangedEvent.MemberProperty->GetFName() == AngleDegreeName)
108           Вызывает OnAngleDegreeChanged()
111         Иначе
111           Если (PropertyChangedEvent.MemberProperty->GetFName() == StartDegreeName)
113             Вызывает OnStartDegreeChanged()
```

<a id="sym-846593"></a>

## UAvaShapeConeDynamicMesh::RegisterMeshes

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeConeDynMesh.cpp, строка 118 · function

```
void UAvaShapeConeDynamicMesh::RegisterMeshes()
```

AST · строки 118–135

```
121 Объявляет — FAvaShapeMeshData BottomMesh(MESH_INDEX_BOTTOM, TEXT("Bottom"), true);
123 Объявляет — FAvaShapeMeshData TopMesh(MESH_INDEX_TOP, TEXT("Top"), true);
125 Объявляет — FAvaShapeMeshData StartMesh(MESH_INDEX_START, TEXT("Start"), false);
127 Объявляет — FAvaShapeMeshData EndMesh(MESH_INDEX_END, TEXT("End"), false);
129 Вызывает RegisterMesh(BottomMesh)
130 Вызывает RegisterMesh(TopMesh)
131 Вызывает RegisterMesh(StartMesh)
132 Вызывает RegisterMesh(EndMesh)
134 Вызывает Super::RegisterMeshes()
```

<a id="sym-846594"></a>

## UAvaShapeConeDynamicMesh::IsMeshVisible

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeConeDynMesh.cpp, строка 137 · function

```
bool UAvaShapeConeDynamicMesh::IsMeshVisible(int32 MeshIndex)
```

AST · строки 137–155

```
139 Если (AngleDegree < UE_KINDA_SMALL_NUMBER)
141   Возвращает false
144 Выбор ветви — switch (MeshIndex)
146   Ветка (MESH_INDEX_TOP)
147     Возвращает TopRadius > 0
148   Ветка (MESH_INDEX_START)
149     Возвращает AngleDegree < 360
150   Ветка (MESH_INDEX_END)
151     Возвращает AngleDegree < 360
152   Ветка default
153     Возвращает true
```

<a id="sym-846595"></a>

## UAvaShapeConeDynamicMesh::OnHeightChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeConeDynMesh.cpp, строка 157 · function

```
void UAvaShapeConeDynamicMesh::OnHeightChanged()
```

Передаёт управление MarkAllMeshesDirty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 157–160

```
159 Вызывает MarkAllMeshesDirty()
```

<a id="sym-846596"></a>

## UAvaShapeConeDynamicMesh::OnBaseRadiusChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeConeDynMesh.cpp, строка 162 · function

```
void UAvaShapeConeDynamicMesh::OnBaseRadiusChanged()
```

Передаёт управление MarkAllMeshesDirty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 162–165

```
164 Вызывает MarkAllMeshesDirty()
```

<a id="sym-846597"></a>

## UAvaShapeConeDynamicMesh::OnNumSidesChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeConeDynMesh.cpp, строка 167 · function

```
void UAvaShapeConeDynamicMesh::OnNumSidesChanged()
```

AST · строки 167–171

```
169 Записывает в NumSides значение FMath::Clamp<uint8>(NumSides, UAvaShapeConeDynamicMesh::MinNumSides, UAvaShapeConeDynamicMesh::MaxNumSides)
170 Вызывает MarkAllMeshesDirty()
```

<a id="sym-846598"></a>

## UAvaShapeConeDynamicMesh::OnAngleDegreeChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeConeDynMesh.cpp, строка 173 · function

```
void UAvaShapeConeDynamicMesh::OnAngleDegreeChanged()
```

Передаёт управление MarkAllMeshesDirty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 173–176

```
175 Вызывает MarkAllMeshesDirty()
```

<a id="sym-846599"></a>

## UAvaShapeConeDynamicMesh::OnStartDegreeChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeConeDynMesh.cpp, строка 178 · function

```
void UAvaShapeConeDynamicMesh::OnStartDegreeChanged()
```

Передаёт управление MarkAllMeshesDirty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 178–181

```
180 Вызывает MarkAllMeshesDirty()
```

<a id="sym-846600"></a>

## UAvaShapeConeDynamicMesh::OnTopRadiusChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeConeDynMesh.cpp, строка 183 · function

```
void UAvaShapeConeDynamicMesh::OnTopRadiusChanged()
```

Передаёт управление MarkAllMeshesDirty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 183–186

```
185 Вызывает MarkAllMeshesDirty()
```

<a id="sym-846601"></a>

## UAvaShapeConeDynamicMesh::CreateBaseUVs

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeConeDynMesh.cpp, строка 188 · function

```
bool UAvaShapeConeDynamicMesh::CreateBaseUVs(FAvaShapeMesh & BaseMesh,FAvaShapeMaterialUVParameters & InUseParams)
```

AST · строки 188–193

```
190 Объявляет — const FVector2D Size(Size3D.X, Size3D.Y);
191 Возвращает ApplyUVsPlanarProjection(BaseMesh, FRotator(180, 0, 0), Size * BaseRadius * 2) && ApplyUVsTransform(BaseMesh, InUseParams, Size, FVector2D(0.5, 0.5))
```

<a id="sym-846602"></a>

## UAvaShapeConeDynamicMesh::GenerateBaseMeshSections

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeConeDynMesh.cpp, строка 195 · function

```
bool UAvaShapeConeDynamicMesh::GenerateBaseMeshSections(FAvaShapeMesh & BottomMesh)
```

AST · строки 195–234

```
198 Объявляет — static const FVector BaseNormal(0, 0, -1);
199 Объявляет — const float Angle = AngleDegree / NumSides;
201 Объявляет — const FVector Scale(1.f, Size3D.Y / Size3D.X, Size3D.Z / Size3D.X);
203 Объявляет — const float ConeHeight = Height * Size3D.X;
204 Объявляет — const FVector InnerBase = FVector(0, 0, (-ConeHeight / 2));
206 Объявляет — const float BottomRadius = (Size3D.X * BaseRadius);
207 Объявляет — const FVector OuterBase = FVector(InnerBase.X + BottomRadius, InnerBase.Y, InnerBase.Z);
209 Объявляет — const FAvaShapeCachedVertex3D BaseVertexCached = CacheVertexCreate(BottomMesh, InnerBase * Scale, BaseNormal);
211 Объявляет — int32 CurVertexIdx = -1;
213 Цикл — for (int32 i = 0; i < NumSides; i++)
216   Объявляет — const float CurSideAngle = StartDegree + (i * Angle);
217   Объявляет — const float NextSideAngle = StartDegree + ((i + 1) * Angle);
219   Вызывает AddVertex(BottomMesh, BaseVertexCached)
220   Если (CurVertexIdx > -1)
222     Вызывает AddVertex(BottomMesh, CurVertexIdx)
224   Иначе
226     Объявляет — FVector CurVertice = OuterBase.RotateAngleAxis(CurSideAngle, FVector::ZAxisVector) * Scale;
227     Вызывает AddVertexRaw(BottomMesh, CurVertice, BaseNormal)
229   Объявляет — FVector NextVertice = OuterBase.RotateAngleAxis(NextSideAngle, FVector::ZAxisVector) * Scale;
230   Записывает в CurVertexIdx значение AddVertexRaw(BottomMesh, NextVertice, BaseNormal)
233 Возвращает true
```

<a id="sym-846603"></a>

## UAvaShapeConeDynamicMesh::CreateTopUVs

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeConeDynMesh.cpp, строка 236 · function

```
bool UAvaShapeConeDynamicMesh::CreateTopUVs(FAvaShapeMesh & TopMesh,FAvaShapeMaterialUVParameters & InUseParams)
```

AST · строки 236–241

```
238 Объявляет — const FVector2D Size(Size3D.X, Size3D.Y);
239 Возвращает ApplyUVsPlanarProjection(TopMesh, FRotator(0), Size * (TopRadius * BaseRadius) * 2) && ApplyUVsTransform(TopMesh, InUseParams, Size, FVector2D(0.5, 0.5))
```

<a id="sym-846604"></a>

## UAvaShapeConeDynamicMesh::GenerateTopMeshSections

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeConeDynMesh.cpp, строка 243 · function

```
bool UAvaShapeConeDynamicMesh::GenerateTopMeshSections(FAvaShapeMesh & TopMesh)
```

AST · строки 243–287

```
245 Если (TopRadius <= 0.f)
247   Возвращает true
251 Объявляет — static const FVector BaseNormal(0, 0, 1);
252 Объявляет — const float Angle = AngleDegree / NumSides;
254 Объявляет — const FVector Scale(1.f, Size3D.Y / Size3D.X, Size3D.Z / Size3D.X);
256 Объявляет — const float ConeHeight = Height * Size3D.X;
257 Объявляет — const FVector InnerBase = FVector(0, 0, (ConeHeight / 2));
259 Объявляет — const float Radius = (Size3D.X * (TopRadius * BaseRadius));
260 Объявляет — const FVector OuterBase = FVector(InnerBase.X + Radius, InnerBase.Y, InnerBase.Z);
262 Объявляет — const FAvaShapeCachedVertex3D BaseVertexCached = CacheVertexCreate(TopMesh, InnerBase * Scale, BaseNormal);
264 Объявляет — int32 CurVertexIdx = -1;
266 Цикл — for (int32 i = 0; i < NumSides; i++)
269   Объявляет — const float CurSideAngle = StartDegree + (i * Angle);
270   Объявляет — const float NextSideAngle = StartDegree + ((i + 1) * Angle);
272   Если (CurVertexIdx > -1)
274     Вызывает AddVertex(TopMesh, CurVertexIdx)
276   Иначе
278     Объявляет — FVector CurVertice = OuterBase.RotateAngleAxis(CurSideAngle, FVector::ZAxisVector) * Scale;
279     Вызывает AddVertexRaw(TopMesh, CurVertice, BaseNormal)
281   Вызывает AddVertex(TopMesh, BaseVertexCached)
282   Объявляет — FVector NextVertice = OuterBase.RotateAngleAxis(NextSideAngle, FVector::ZAxisVector) * Scale;
283   Записывает в CurVertexIdx значение AddVertexRaw(TopMesh, NextVertice, BaseNormal)
286 Возвращает true
```

<a id="sym-846605"></a>

## UAvaShapeConeDynamicMesh::GenerateConeMeshSections

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeConeDynMesh.cpp, строка 289 · function

```
bool UAvaShapeConeDynamicMesh::GenerateConeMeshSections(FAvaShapeMesh & ConeMesh)
```

AST · строки 289–374

```
291 Объявляет — const float Angle = AngleDegree / NumSides;
293 Объявляет — const FVector Scale(1.f, Size3D.Y / Size3D.X, Size3D.Z / Size3D.X);
295 Объявляет — const float ConeHeight = Height * Size3D.X;
296 Объявляет — const FVector InnerBase(0, 0, (-ConeHeight / 2));
298 Объявляет — const float BottomRadius = (Size3D.X * BaseRadius);
299 Объявляет — const FVector OuterBase = FVector(InnerBase.X + BottomRadius, InnerBase.Y, InnerBase.Z);
301 Объявляет — const float CapRadius = (Size3D.X * (TopRadius * BaseRadius));
302 Объявляет — const FVector TopBase(InnerBase.X + CapRadius, InnerBase.Y, InnerBase.Z + ConeHeight);
305 Объявляет — const FVector BottomTop = TopBase - OuterBase;
306 Объявляет — FRotator Rot = FRotationMatrix::MakeFromX(BottomTop).Rotator();
307 Объявляет — const FVector Normal = FVector::XAxisVector.RotateAngleAxis(Rot.Pitch - 90.f, FVector::YAxisVector);
310 Объявляет — int32 CurVertexIdx = -1;
312 Объявляет — TArray<int32> CachedVertexIdx;
314 Цикл — for (int32 i = 0; i < NumSides; i++)
317   Объявляет — const float CurSideAngle = StartDegree + (i * Angle);
318   Объявляет — const float NextSideAngle = StartDegree + ((i + 1) * Angle);
320   Если (CurVertexIdx > -1)
322     Вызывает AddVertex(ConeMesh, CurVertexIdx)
324   Иначе
327     Объявляет — FVector CurVertice = OuterBase.RotateAngleAxis(CurSideAngle, FVector::ZAxisVector) * Scale;
328     Объявляет — FVector CurNormal = Normal.RotateAngleAxis(CurSideAngle, FVector::ZAxisVector);
329     Вызывает AddVertexRaw(ConeMesh, CurVertice, CurNormal)
332   Объявляет — FVector TopVertice = TopBase.RotateAngleAxis(CurSideAngle, FVector::ZAxisVector) * Scale;
333   Объявляет — FVector TopNormal = Normal.RotateAngleAxis(CurSideAngle, FVector::ZAxisVector);
334   Вызывает CachedVertexIdx.Add(AddVertexRaw(ConeMesh, TopVertice, TopNormal))
336   Если (i != NumSides)
338     Объявляет — FVector NextVertice = OuterBase.RotateAngleAxis(NextSideAngle, FVector::ZAxisVector) * Scale;
339     Объявляет — FVector NextNormal = Normal.RotateAngleAxis(NextSideAngle, FVector::ZAxisVector);
340     Записывает в CurVertexIdx значение AddVertexRaw(ConeMesh, NextVertice, NextNormal)
341     Вызывает CachedVertexIdx.Add(CurVertexIdx)
343   Иначе
345     Записывает в CurVertexIdx значение 0
346     Вызывает AddVertex(ConeMesh, CurVertexIdx)
352 Если (TopRadius > 0 && CachedVertexIdx.Num() >= 2)
354   Цикл — for (int32 i = 2; i < CachedVertexIdx.Num(); i += 2)
356     Вызывает AddVertex(ConeMesh, CachedVertexIdx[i - 1])
357     Вызывает AddVertex(ConeMesh, CachedVertexIdx[i - 2])
358     Вызывает AddVertex(ConeMesh, CachedVertexIdx[i])
361   Объявляет — const float FinalSideAngle = StartDegree + (NumSides * Angle);
363   Объявляет — FVector TopVertice = TopBase.RotateAngleAxis(FinalSideAngle, FVector::ZAxisVector) * Scale;
364   Объявляет — FVector TopNormal = Normal.RotateAngleAxis(FinalSideAngle, FVector::ZAxisVector);
365   Вызывает AddVertexRaw(ConeMesh, TopVertice, TopNormal)
366   Объявляет — FVector CurVertice = OuterBase.RotateAngleAxis(FinalSideAngle, FVector::ZAxisVector) * Scale;
367   Объявляет — FVector CurNormal = Normal.RotateAngleAxis(FinalSideAngle, FVector::ZAxisVector);
368   Вызывает AddVertexRaw(ConeMesh, CurVertice, CurNormal)
369   Объявляет — int32 Last = CachedVertexIdx[CachedVertexIdx.Num() - 2];
370   Вызывает AddVertex(ConeMesh, Last)
373 Возвращает true
```

<a id="sym-846606"></a>

## UAvaShapeConeDynamicMesh::CreateStartUVs

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeConeDynMesh.cpp, строка 376 · function

```
bool UAvaShapeConeDynamicMesh::CreateStartUVs(FAvaShapeMesh & StartMesh,FAvaShapeMaterialUVParameters & InUseParams)
```

AST · строки 376–387

```
379 Объявляет — const FVector XAxis = FVector(1, 0, 0).RotateAngleAxis(StartDegree, FVector::ZAxisVector);
380 Объявляет — FRotator Rot = UKismetMathLibrary::MakeRotFromX(XAxis);
381 Записывает в Rot.Roll значение 90
382 Объявляет — const float HSize = FMath::Sqrt(FMath::Pow(XAxis.X * Size3D.X, 2) + FMath::Pow(XAxis.Y * Size3D.Y, 2));
384 Объявляет — const FVector2D Size(HSize * BaseRadius, Size3D.Z * Height);
385 Возвращает ApplyUVsPlanarProjection(StartMesh, Rot, Size) && ApplyUVsTransform(StartMesh, InUseParams, Size, FVector2D(0, 0.5))
```

<a id="sym-846607"></a>

## UAvaShapeConeDynamicMesh::GenerateStartMeshSections

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeConeDynMesh.cpp, строка 389 · function

```
bool UAvaShapeConeDynamicMesh::GenerateStartMeshSections(FAvaShapeMesh & StartMesh)
```

AST · строки 389–422

```
391 Если (AngleDegree >= 360.f)
393   Возвращает true
396 Объявляет — const float StartAngle = StartDegree;
397 Объявляет — const FVector StartNormal = FVector(0, -1, 0).RotateAngleAxis(StartAngle, FVector::ZAxisVector);
398 Объявляет — const FVector Scale(1.f, Size3D.Y / Size3D.X, Size3D.Z / Size3D.X);
400 Объявляет — const float ConeHeight = Height * Size3D.X;
401 Объявляет — const FVector InnerBase(0, 0, (-ConeHeight / 2));
403 Объявляет — const float BottomRadius = (Size3D.X * BaseRadius);
404 Объявляет — const FVector OuterBase = FVector(InnerBase.X + BottomRadius, InnerBase.Y, InnerBase.Z).RotateAngleAxis(StartAngle, FVector::ZAxisVector);
406 Объявляет — const float CapRadius = (Size3D.X * (TopRadius * BaseRadius));
407 Объявляет — const FVector TopOuterBase = FVector(InnerBase.X + CapRadius, InnerBase.Y, InnerBase.Z + ConeHeight).RotateAngleAxis(StartAngle, FVector::ZAxisVector);
408 Объявляет — const FVector TopInnerBase(0, 0, (ConeHeight / 2));
410 Объявляет — int32 TopInnerBaseIdx = AddVertexRaw(StartMesh, TopInnerBase * Scale, StartNormal);
411 Объявляет — int32 OuterBaseIdx = AddVertexRaw(StartMesh, OuterBase * Scale, StartNormal);
412 Вызывает AddVertexRaw(StartMesh, InnerBase * Scale, StartNormal)
414 Если (TopRadius > 0.f)
416   Вызывает AddVertexRaw(StartMesh, TopOuterBase * Scale, StartNormal)
417   Вызывает AddVertex(StartMesh, OuterBaseIdx)
418   Вызывает AddVertex(StartMesh, TopInnerBaseIdx)
421 Возвращает true
```

<a id="sym-846608"></a>

## UAvaShapeConeDynamicMesh::CreateEndUVs

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeConeDynMesh.cpp, строка 424 · function

```
bool UAvaShapeConeDynamicMesh::CreateEndUVs(FAvaShapeMesh & EndMesh,FAvaShapeMaterialUVParameters & InUseParams)
```

AST · строки 424–435

```
427 Объявляет — const FVector XAxis = FVector(1, 0, 0).RotateAngleAxis(StartDegree + AngleDegree, FVector::ZAxisVector);
428 Объявляет — FRotator Rot = UKismetMathLibrary::MakeRotFromX(XAxis);
429 Записывает в Rot.Roll значение 90
430 Объявляет — const float HSize = FMath::Sqrt(FMath::Pow(XAxis.X * Size3D.X, 2) + FMath::Pow(XAxis.Y * Size3D.Y, 2));
432 Объявляет — const FVector2D Size(HSize * BaseRadius, Size3D.Z * Height);
433 Возвращает ApplyUVsPlanarProjection(EndMesh, Rot, Size) && ApplyUVsTransform(EndMesh, InUseParams, Size, FVector2D(0, 0.5))
```

<a id="sym-846609"></a>

## UAvaShapeConeDynamicMesh::GenerateEndMeshSections

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeConeDynMesh.cpp, строка 437 · function

```
bool UAvaShapeConeDynamicMesh::GenerateEndMeshSections(FAvaShapeMesh & EndMesh)
```

AST · строки 437–470

```
439 Если (AngleDegree >= 360.f)
441   Возвращает true
444 Объявляет — const float EndAngle = StartDegree + AngleDegree;
445 Объявляет — const FVector EndNormal = FVector(0, 1, 0).RotateAngleAxis(EndAngle, FVector::ZAxisVector);
446 Объявляет — const FVector Scale(1.f, Size3D.Y / Size3D.X, Size3D.Z / Size3D.X);
448 Объявляет — const float ConeHeight = Height * Size3D.X;
449 Объявляет — const FVector InnerBase(0, 0, (-ConeHeight / 2));
451 Объявляет — const float BottomRadius = (Size3D.X * BaseRadius);
452 Объявляет — const FVector OuterBase = FVector(InnerBase.X + BottomRadius, InnerBase.Y, InnerBase.Z).RotateAngleAxis(EndAngle, FVector::ZAxisVector);
454 Объявляет — const float CapRadius = (Size3D.X * (TopRadius * BaseRadius));
455 Объявляет — const FVector TopOuterBase = FVector(InnerBase.X + CapRadius, InnerBase.Y, InnerBase.Z + ConeHeight).RotateAngleAxis(EndAngle, FVector::ZAxisVector);
456 Объявляет — const FVector TopInnerBase(0, 0, (ConeHeight / 2));
458 Объявляет — int32 OuterBaseIdx = AddVertexRaw(EndMesh, OuterBase * Scale, EndNormal);
459 Объявляет — int32 TopInnerBaseIdx = AddVertexRaw(EndMesh, TopInnerBase * Scale, EndNormal);
460 Вызывает AddVertexRaw(EndMesh, InnerBase * Scale, EndNormal)
462 Если (TopRadius > 0.f)
464   Вызывает AddVertex(EndMesh, OuterBaseIdx)
465   Вызывает AddVertexRaw(EndMesh, TopOuterBase * Scale, EndNormal)
466   Вызывает AddVertex(EndMesh, TopInnerBaseIdx)
469 Возвращает true
```

<a id="sym-846610"></a>

## UAvaShapeConeDynamicMesh::CreateConeUVs

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeConeDynMesh.cpp, строка 472 · function

```
bool UAvaShapeConeDynamicMesh::CreateConeUVs(FAvaShapeMesh & ConeMesh,FAvaShapeMaterialUVParameters & InUseParams)
```

AST · строки 472–488

```
474 Объявляет — const int32 Sides = NumSides + (TopRadius > 0 ? 1 : 0);
475 Объявляет — const float Fraction = -1.f / Sides;
476 Вызывает ConeMesh.UVs.Add(FVector2D(Fraction * 0, 1.f))
477 Цикл — for (int32 i = 0; i < Sides; i++)
479   Вызывает ConeMesh.UVs.Add((FVector2D(Fraction * i, 0.f)))
480   Вызывает ConeMesh.UVs.Add((FVector2D(Fraction * (i + 1), 1.f)))
483 Объявляет — const float HSize = Height * Size3D.Z;
484 Объявляет — const float WSize = 2 * PI * (BaseRadius * Size3D.X / 2);
486 Возвращает ApplyUVsManually(ConeMesh) && ApplyUVsTransform(ConeMesh, InUseParams, FVector2D(WSize, HSize), FVector2D(0))
```

<a id="sym-846611"></a>

## UAvaShapeConeDynamicMesh::CreateUVs

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeConeDynMesh.cpp, строка 490 · function

```
bool UAvaShapeConeDynamicMesh::CreateUVs(FAvaShapeMesh & InMesh,FAvaShapeMaterialUVParameters & InParams)
```

AST · строки 490–513

```
492 Если (InMesh.Vertices.Num() == 0)
494   Возвращает false
497 Выбор ветви — switch (InMesh.GetMeshIndex())
499   Ветка MESH_INDEX_PRIMARY
500     Возвращает CreateConeUVs(InMesh, InParams)
501   Ветка MESH_INDEX_BOTTOM
502     Возвращает CreateBaseUVs(InMesh, InParams)
503   Ветка MESH_INDEX_TOP
504     Возвращает CreateTopUVs(InMesh, InParams)
505   Ветка MESH_INDEX_START
506     Возвращает CreateStartUVs(InMesh, InParams)
507   Ветка MESH_INDEX_END
508     Возвращает CreateEndUVs(InMesh, InParams)
509   Ветка default
509     Операция — ;
512 Возвращает Super::CreateUVs(InMesh, InParams)
```

<a id="sym-846612"></a>

## UAvaShapeConeDynamicMesh::CanUpdateMeshInAnyThread

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeConeDynMesh.cpp, строка 515 · function

```
bool UAvaShapeConeDynamicMesh::CanUpdateMeshInAnyThread() const
```

AST · строки 515–518

```
517 Возвращает GetClass() == UAvaShapeConeDynamicMesh::StaticClass()
```

<a id="sym-846613"></a>

## UAvaShapeConeDynamicMesh::CreateMesh

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeConeDynMesh.cpp, строка 520 · function

```
bool UAvaShapeConeDynamicMesh::CreateMesh(FAvaShapeMesh & InMesh)
```

AST · строки 520–543

```
522 Если (!Super::CreateMesh(InMesh))
524   Возвращает false
527 Выбор ветви — switch (InMesh.GetMeshIndex())
529   Ветка MESH_INDEX_PRIMARY
530     Возвращает GenerateConeMeshSections(InMesh)
531   Ветка MESH_INDEX_BOTTOM
532     Возвращает GenerateBaseMeshSections(InMesh)
533   Ветка MESH_INDEX_TOP
534     Возвращает GenerateTopMeshSections(InMesh)
535   Ветка MESH_INDEX_START
536     Возвращает GenerateStartMeshSections(InMesh)
537   Ветка MESH_INDEX_END
538     Возвращает GenerateEndMeshSections(InMesh)
539   Ветка default
539     Операция — ;
542 Возвращает true
```

<a id="sym-846614"></a>

## UAvaShapeCubeDynamicMesh::SetSegment

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeCubeDynMesh.cpp, строка 11 · function

```
void UAvaShapeCubeDynamicMesh::SetSegment(float InSegment)
```

AST · строки 11–25

```
13 Если (Segment == InSegment)
15   Завершает вызов без значения
18 Если (InSegment < 0.01f)
20   Завершает вызов без значения
23 Записывает в Segment значение InSegment
24 Вызывает OnSegmentChanged()
```

<a id="sym-846615"></a>

## UAvaShapeCubeDynamicMesh::SetBevelSizeRatio

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeCubeDynMesh.cpp, строка 27 · function

```
void UAvaShapeCubeDynamicMesh::SetBevelSizeRatio(float InBevel)
```

AST · строки 27–41

```
29 Если (BevelSizeRatio == InBevel)
31   Завершает вызов без значения
34 Если (InBevel < 0 || InBevel > GetMaxBevelSize())
36   Завершает вызов без значения
39 Записывает в BevelSizeRatio значение InBevel
40 Вызывает OnBevelSizeChanged()
```

<a id="sym-846616"></a>

## UAvaShapeCubeDynamicMesh::SetBevelNum

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeCubeDynMesh.cpp, строка 43 · function

```
void UAvaShapeCubeDynamicMesh::SetBevelNum(uint8 InBevel)
```

AST · строки 43–57

```
45 Если (BevelNum == InBevel)
47   Завершает вызов без значения
50 Если (InBevel < UAvaShapeCubeDynamicMesh::MinBevelNum || InBevel > UAvaShapeCubeDynamicMesh::MaxBevelNum)
52   Завершает вызов без значения
55 Записывает в BevelNum значение InBevel
56 Вызывает OnBevelNumChanged()
```

<a id="sym-846617"></a>

## UAvaShapeCubeDynamicMesh::PostEditChangeProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeCubeDynMesh.cpp, строка 60 · function

```
void UAvaShapeCubeDynamicMesh::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 60–80

```
62 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
64 Объявляет — static FName SegmentName = GET_MEMBER_NAME_CHECKED(UAvaShapeCubeDynamicMesh, Segment);
65 Объявляет — static FName BevelSizeName = GET_MEMBER_NAME_CHECKED(UAvaShapeCubeDynamicMesh, BevelSizeRatio);
66 Объявляет — static FName BevelNumName = GET_MEMBER_NAME_CHECKED(UAvaShapeCubeDynamicMesh, BevelNum);
68 Если (PropertyChangedEvent.MemberProperty->GetFName() == SegmentName)
70   Вызывает OnSegmentChanged()
72 Иначе
72   Если (PropertyChangedEvent.MemberProperty->GetFName() == BevelSizeName)
74     Вызывает OnBevelSizeChanged()
76   Иначе
76     Если (PropertyChangedEvent.MemberProperty->GetFName() == BevelNumName)
78       Вызывает OnBevelNumChanged()
```

<a id="sym-846618"></a>

## UAvaShapeCubeDynamicMesh::RegisterMeshes

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeCubeDynMesh.cpp, строка 83 · function

```
void UAvaShapeCubeDynamicMesh::RegisterMeshes()
```

AST · строки 83–103

```
86 Объявляет — FAvaShapeMeshData TopMesh(MESH_INDEX_TOP, TEXT("Top"), true);
88 Объявляет — FAvaShapeMeshData BottomMesh(MESH_INDEX_BOTTOM, TEXT("Bottom"), true);
90 Объявляет — FAvaShapeMeshData BackMesh(MESH_INDEX_BACK, TEXT("Back"), true);
92 Объявляет — FAvaShapeMeshData LeftMesh(MESH_INDEX_LEFT, TEXT("Left"), true);
94 Объявляет — FAvaShapeMeshData RightMesh(MESH_INDEX_RIGHT, TEXT("Right"), true);
96 Вызывает RegisterMesh(TopMesh)
97 Вызывает RegisterMesh(BottomMesh)
98 Вызывает RegisterMesh(BackMesh)
99 Вызывает RegisterMesh(LeftMesh)
100 Вызывает RegisterMesh(RightMesh)
102 Вызывает Super::RegisterMeshes()
```

<a id="sym-846619"></a>

## UAvaShapeCubeDynamicMesh::IsMeshVisible

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeCubeDynMesh.cpp, строка 105 · function

```
bool UAvaShapeCubeDynamicMesh::IsMeshVisible(int32 MeshIndex)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 105–109

```
108 Возвращает true
```

<a id="sym-846620"></a>

## UAvaShapeCubeDynamicMesh::OnSizeChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeCubeDynMesh.cpp, строка 111 · function

```
void UAvaShapeCubeDynamicMesh::OnSizeChanged()
```

Передаёт управление MarkAllMeshesDirty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 111–114

```
113 Вызывает MarkAllMeshesDirty()
```

<a id="sym-846621"></a>

## UAvaShapeCubeDynamicMesh::CanUpdateMeshInAnyThread

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeCubeDynMesh.cpp, строка 116 · function

```
bool UAvaShapeCubeDynamicMesh::CanUpdateMeshInAnyThread() const
```

AST · строки 116–119

```
118 Возвращает GetClass() == UAvaShapeCubeDynamicMesh::StaticClass()
```

<a id="sym-846622"></a>

## UAvaShapeCubeDynamicMesh::OnSegmentChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeCubeDynMesh.cpp, строка 121 · function

```
void UAvaShapeCubeDynamicMesh::OnSegmentChanged()
```

Передаёт управление MarkAllMeshesDirty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 121–124

```
123 Вызывает MarkAllMeshesDirty()
```

<a id="sym-846623"></a>

## UAvaShapeCubeDynamicMesh::OnBevelSizeChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeCubeDynMesh.cpp, строка 126 · function

```
void UAvaShapeCubeDynamicMesh::OnBevelSizeChanged()
```

AST · строки 126–133

```
128 Если (BevelSizeRatio > GetMaxBevelSize())
130   Записывает в BevelSizeRatio значение GetMaxBevelSize()
132 Вызывает MarkAllMeshesDirty()
```

<a id="sym-846624"></a>

## UAvaShapeCubeDynamicMesh::OnBevelNumChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeCubeDynMesh.cpp, строка 135 · function

```
void UAvaShapeCubeDynamicMesh::OnBevelNumChanged()
```

AST · строки 135–142

```
137 Записывает в BevelNum значение FMath::Clamp<uint8>(BevelNum, UAvaShapeCubeDynamicMesh::MinBevelNum, UAvaShapeCubeDynamicMesh::MaxBevelNum)
138 Если (BevelSizeRatio > 0)
140   Вызывает MarkAllMeshesDirty()
```

<a id="sym-846625"></a>

## UAvaShapeCubeDynamicMesh::GetMaxBevelSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeCubeDynMesh.cpp, строка 144 · function

```
float UAvaShapeCubeDynamicMesh::GetMaxBevelSize() const
```

AST · строки 144–147

```
146 Возвращает FMath::Min(FMath::Min(Size3D.X / 2, Size3D.Y / 2), Size3D.Z / 2) - 0.1f
```

<a id="sym-846626"></a>

## UAvaShapeCubeDynamicMesh::GetBevelSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeCubeDynMesh.cpp, строка 149 · function

```
FVector UAvaShapeCubeDynamicMesh::GetBevelSize() const
```

AST · строки 149–153

```
151 Объявляет — const float MinSegment = FMath::Min(GetMaxBevelSize(), BevelSizeRatio);
152 Возвращает FVector( MinSegment, MinSegment, MinSegment)
```

<a id="sym-846627"></a>

## UAvaShapeCubeDynamicMesh::GetSegmentSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeCubeDynMesh.cpp, строка 155 · function

```
FVector UAvaShapeCubeDynamicMesh::GetSegmentSize() const
```

AST · строки 155–158

```
157 Возвращает FVector(Segment * (Size3D.X / 2), Segment * (Size3D.Y / 2), Segment * (Size3D.Z / 2))
```

<a id="sym-846628"></a>

## UAvaShapeCubeDynamicMesh::GetScaleSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeCubeDynMesh.cpp, строка 160 · function

```
FVector UAvaShapeCubeDynamicMesh::GetScaleSize() const
```

AST · строки 160–163

```
162 Возвращает FVector::OneVector
```

<a id="sym-846629"></a>

## UAvaShapeCubeDynamicMesh::CreateBevelCorner

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeCubeDynMesh.cpp, строка 165 · function

```
void UAvaShapeCubeDynamicMesh::CreateBevelCorner(FAvaShapeMesh & InMesh,const FVector & CornerStartLoc,const FVector & CornerEndLoc,const FVector & StartNormal,int32 PrevStartIdx,int32 PrevEndIdx,const FVector & BevelSize,const FVector & Scale,const FVector & CornerStartVtxLoc,const FVector & CornerEndVtxLoc)
```

AST · строки 165–258

```
168 Объявляет — const FVector Axis = UKismetMathLibrary::GetDirectionUnitVector(CornerStartLoc, CornerEndLoc);
169 Объявляет — const float AngleRot = 45.f / BevelNum;
171 Объявляет — const FVector CornerStart = CornerStartLoc - (StartNormal * BevelSize);
172 Объявляет — const FVector CornerEnd = CornerEndLoc - (StartNormal * BevelSize);
174 Объявляет — int32 NextEndIdx(-1);
175 Объявляет — int32 NextStartIdx(-1);
177 Цикл — for (int32 CurBevel = 0; CurBevel < BevelNum; CurBevel++)
179   Объявляет — const FVector NextNormal = StartNormal.RotateAngleAxis(AngleRot * (CurBevel + 1), Axis);
181   Вызывает AddVertex(InMesh, PrevStartIdx)
182   Вызывает AddVertex(InMesh, PrevEndIdx)
183   Записывает в NextEndIdx значение AddVertexRaw(InMesh, (CornerEnd + (NextNormal * BevelSize)) * Scale, NextNormal)
185   Вызывает AddVertex(InMesh, PrevStartIdx)
186   Вызывает AddVertex(InMesh, NextEndIdx)
187   Записывает в NextStartIdx значение AddVertexRaw(InMesh, (CornerStart + (NextNormal * BevelSize)) * Scale, NextNormal)
189   Объявляет — const FVector CurNormal = StartNormal.RotateAngleAxis(AngleRot * CurBevel, Axis);
192   Объявляет — FVector CornerStartNormal = UKismetMathLibrary::GetDirectionUnitVector(CornerStart, CornerStartVtxLoc);
193   Объявляет — FVector CenterStartLoc = (CornerStart + (CornerStartNormal * BevelSize));
195   Объявляет — FVector CurStartLoc = CornerStart + (CurNormal * BevelSize);
196   Объявляет — FVector NextStartLoc = CornerStart + (NextNormal * BevelSize);
198   Объявляет — int32 PrevStartSideIdx(PrevStartIdx);
199   Объявляет — int32 NextStartSideIdx(NextStartIdx);
201   Цикл — for (int32 SideBevel = 1; SideBevel < BevelNum; SideBevel++)
203     Объявляет — FVector CurLoc = UKismetMathLibrary::VLerp(CurStartLoc, CenterStartLoc, (1.0 * SideBevel) / (BevelNum * 1.0));
204     Объявляет — FVector CurSideBevelNormal = UKismetMathLibrary::GetDirectionUnitVector(CornerStart, CurLoc);
206     Вызывает AddVertex(InMesh, PrevStartSideIdx)
207     Вызывает AddVertex(InMesh, NextStartSideIdx)
208     Записывает в PrevStartSideIdx значение AddVertexRaw(InMesh, (CornerStart + (CurSideBevelNormal * BevelSize)) * Scale, CurSideBevelNormal)
210     Объявляет — FVector NextLoc = UKismetMathLibrary::VLerp(NextStartLoc, CenterStartLoc, (1.0 * SideBevel) / (BevelNum * 1.0));
211     Объявляет — FVector NextSideBevelNormal = UKismetMathLibrary::GetDirectionUnitVector(CornerStart, NextLoc);
213     Вызывает AddVertex(InMesh, PrevStartSideIdx)
214     Вызывает AddVertex(InMesh, NextStartSideIdx)
215     Записывает в NextStartSideIdx значение AddVertexRaw(InMesh, (CornerStart + (NextSideBevelNormal * BevelSize)) * Scale, NextSideBevelNormal)
219   Вызывает AddVertex(InMesh, PrevStartSideIdx)
220   Вызывает AddVertex(InMesh, NextStartSideIdx)
221   Вызывает AddVertexRaw(InMesh, CenterStartLoc * Scale, CornerStartNormal)
224   Объявляет — FVector CornerEndNormal = UKismetMathLibrary::GetDirectionUnitVector(CornerEnd, CornerEndVtxLoc);
225   Объявляет — FVector CenterEndLoc = (CornerEnd + (CornerEndNormal * BevelSize));
227   Объявляет — FVector CurEndLoc = CornerEnd + (CurNormal * BevelSize);
228   Объявляет — FVector NextEndLoc = CornerEnd + (NextNormal * BevelSize);
230   Объявляет — int32 PrevEndSideIdx(PrevEndIdx);
231   Объявляет — int32 NextEndSideIdx(NextEndIdx);
233   Цикл — for (int32 SideBevel = 1; SideBevel < BevelNum; SideBevel++)
235     Объявляет — FVector CurLoc = UKismetMathLibrary::VLerp(CurEndLoc, CenterEndLoc, (1.0 * SideBevel) / (BevelNum * 1.0));
236     Объявляет — FVector CurSideBevelNormal = UKismetMathLibrary::GetDirectionUnitVector(CornerEnd, CurLoc);
238     Вызывает AddVertex(InMesh, NextEndSideIdx)
239     Вызывает AddVertex(InMesh, PrevEndSideIdx)
240     Записывает в PrevEndSideIdx значение AddVertexRaw(InMesh, (CornerEnd + CurSideBevelNormal * BevelSize) * Scale, CurSideBevelNormal)
242     Объявляет — FVector NextLoc = UKismetMathLibrary::VLerp(NextEndLoc, CenterEndLoc, (1.0 * SideBevel) / (BevelNum * 1.0));
243     Объявляет — FVector NextSideBevelNormal = UKismetMathLibrary::GetDirectionUnitVector(CornerEnd, NextLoc);
245     Вызывает AddVertex(InMesh, NextEndSideIdx)
246     Вызывает AddVertex(InMesh, PrevEndSideIdx)
247     Записывает в NextEndSideIdx значение AddVertexRaw(InMesh, (CornerEnd + NextSideBevelNormal * BevelSize) * Scale, NextSideBevelNormal)
251   Вызывает AddVertex(InMesh, NextEndSideIdx)
252   Вызывает AddVertex(InMesh, PrevEndSideIdx)
253   Вызывает AddVertexRaw(InMesh, CenterEndLoc * Scale, CornerEndNormal)
255   Записывает в PrevEndIdx значение NextEndIdx
256   Записывает в PrevStartIdx значение NextStartIdx
```

<a id="sym-846630"></a>

## UAvaShapeCubeDynamicMesh::GenerateBottomMeshSections

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeCubeDynMesh.cpp, строка 260 · function

```
bool UAvaShapeCubeDynamicMesh::GenerateBottomMeshSections(FAvaShapeMesh & BottomMesh)
```

AST · строки 260–301

```
262 Объявляет — const FVector SegmentSize(GetSegmentSize());
263 Объявляет — const FVector BevelSize(GetBevelSize());
264 Объявляет — const FVector Scale(GetScaleSize());
268 Объявляет — static const FVector BottomNormal(0, 0, -1);
270 Объявляет — const FVector BottomLeftLoc(-(SegmentSize.X - BevelSize.X), -(SegmentSize.Y - BevelSize.Y), -SegmentSize.Z);
271 Объявляет — const FAvaShapeCachedVertex3D BottomLeft = CacheVertexCreate(BottomMesh, BottomLeftLoc * Scale, BottomNormal);
272 Объявляет — const FVector BottomRightLoc((SegmentSize.X - BevelSize.X), (SegmentSize.Y - BevelSize.Y), -SegmentSize.Z);
273 Объявляет — const FAvaShapeCachedVertex3D BottomRight = CacheVertexCreate(BottomMesh, BottomRightLoc * Scale, BottomNormal);
275 Вызывает AddVertex(BottomMesh, BottomLeft)
276 Объявляет — const FVector BottomLeftLoc2 = FVector((SegmentSize.X - BevelSize.X), -(SegmentSize.Y - BevelSize.Y), -SegmentSize.Z);
277 Объявляет — int32 BottomLeftIdx = AddVertexRaw(BottomMesh, BottomLeftLoc2 * Scale, BottomNormal);
278 Вызывает AddVertex(BottomMesh, BottomRight)
280 Вызывает AddVertex(BottomMesh, BottomRight)
281 Объявляет — const FVector BottomRightLoc2 = FVector(-(SegmentSize.X - BevelSize.X), (SegmentSize.Y - BevelSize.Y), -SegmentSize.Z);
282 Объявляет — int32 BottomRightIdx = AddVertexRaw(BottomMesh, BottomRightLoc2 * Scale, BottomNormal);
283 Вызывает AddVertex(BottomMesh, BottomLeft)
285 Если (BevelSizeRatio > 0)
287   Вызывает CreateBevelCorner(BottomMesh, BottomRightLoc2, BottomRightLoc, BottomNormal, BottomRightIdx, BottomRight.Index, BevelSize, Scale, FVector(-SegmentSize.X, SegmentSize.Y, -SegmentSize.Z), FVector(SegmentSize.X, SegmentSize.Y, -SegmentSize.Z))
290   Вызывает CreateBevelCorner(BottomMesh, BottomRightLoc, BottomLeftLoc2, BottomNormal, BottomRight.Index, BottomLeftIdx, BevelSize, Scale, FVector(SegmentSize.X, SegmentSize.Y, -SegmentSize.Z), FVector(SegmentSize.X, -SegmentSize.Y, -SegmentSize.Z))
293   Вызывает CreateBevelCorner(BottomMesh, BottomLeftLoc2, BottomLeftLoc, BottomNormal, BottomLeftIdx, BottomLeft.Index, BevelSize, Scale, FVector(SegmentSize.X, -SegmentSize.Y, -SegmentSize.Z), FVector(-SegmentSize.X, -SegmentSize.Y, -SegmentSize.Z))
296   Вызывает CreateBevelCorner(BottomMesh, BottomLeftLoc, BottomRightLoc2, BottomNormal, BottomLeft.Index, BottomRightIdx, BevelSize, Scale, FVector(-SegmentSize.X, -SegmentSize.Y, -SegmentSize.Z), FVector(-SegmentSize.X, SegmentSize.Y, -SegmentSize.Z))
300 Возвращает true
```

<a id="sym-846631"></a>

## UAvaShapeCubeDynamicMesh::GenerateTopMeshSections

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeCubeDynMesh.cpp, строка 303 · function

```
bool UAvaShapeCubeDynamicMesh::GenerateTopMeshSections(FAvaShapeMesh & TopMesh)
```

AST · строки 303–347

```
305 Объявляет — const FVector SegmentSize(GetSegmentSize());
306 Объявляет — const FVector BevelSize(GetBevelSize());
307 Объявляет — const FVector Scale(GetScaleSize());
311 Объявляет — static const FVector TopNormal(0, 0, 1);
313 Объявляет — const FVector TopLeftLoc(-(SegmentSize.X - BevelSize.X), -(SegmentSize.Y - BevelSize.Y), SegmentSize.Z);
314 Объявляет — const FAvaShapeCachedVertex3D TopLeft = CacheVertexCreate(TopMesh, TopLeftLoc * Scale, TopNormal);
316 Объявляет — const FVector TopRightLoc((SegmentSize.X - BevelSize.X), (SegmentSize.Y - BevelSize.Y), SegmentSize.Z);
317 Объявляет — const FAvaShapeCachedVertex3D TopRight = CacheVertexCreate(TopMesh, TopRightLoc * Scale, TopNormal);
319 Вызывает AddVertex(TopMesh, TopLeft)
320 Вызывает AddVertex(TopMesh, TopRight)
322 Объявляет — const FVector TopLeftLoc2 = FVector((SegmentSize.X - BevelSize.X), -(SegmentSize.Y - BevelSize.Y), SegmentSize.Z);
323 Объявляет — int32 TopLeftIdx = AddVertexRaw(TopMesh, TopLeftLoc2 * Scale, TopNormal);
325 Вызывает AddVertex(TopMesh, TopRight)
326 Вызывает AddVertex(TopMesh, TopLeft)
328 Объявляет — const FVector TopRightLoc2 = FVector(-(SegmentSize.X - BevelSize.X), (SegmentSize.Y - BevelSize.Y), SegmentSize.Z);
329 Объявляет — int32 TopRightIdx = AddVertexRaw(TopMesh, TopRightLoc2 * Scale, TopNormal);
331 Если (BevelSizeRatio > 0)
333   Вызывает CreateBevelCorner(TopMesh, TopLeftLoc2, TopRightLoc, TopNormal, TopLeftIdx, TopRight.Index, BevelSize, Scale, FVector(SegmentSize.X, -SegmentSize.Y, SegmentSize.Z), FVector(SegmentSize.X, SegmentSize.Y, SegmentSize.Z))
336   Вызывает CreateBevelCorner(TopMesh, TopRightLoc, TopRightLoc2, TopNormal, TopRight.Index, TopRightIdx, BevelSize, Scale, FVector(SegmentSize.X, SegmentSize.Y, SegmentSize.Z), FVector(-SegmentSize.X, SegmentSize.Y, SegmentSize.Z))
339   Вызывает CreateBevelCorner(TopMesh, TopRightLoc2, TopLeftLoc, TopNormal, TopRightIdx, TopLeft.Index, BevelSize, Scale, FVector(-SegmentSize.X, SegmentSize.Y, SegmentSize.Z), FVector(-SegmentSize.X, -SegmentSize.Y, SegmentSize.Z))
342   Вызывает CreateBevelCorner(TopMesh, TopLeftLoc, TopLeftLoc2, TopNormal, TopLeft.Index, TopLeftIdx, BevelSize, Scale, FVector(-SegmentSize.X, -SegmentSize.Y, SegmentSize.Z), FVector(SegmentSize.X, -SegmentSize.Y, SegmentSize.Z))
346 Возвращает true
```

<a id="sym-846632"></a>

## UAvaShapeCubeDynamicMesh::GenerateFrontMeshSections

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeCubeDynMesh.cpp, строка 349 · function

```
bool UAvaShapeCubeDynamicMesh::GenerateFrontMeshSections(FAvaShapeMesh & FrontMesh)
```

AST · строки 349–391

```
351 Объявляет — const FVector SegmentSize(GetSegmentSize());
352 Объявляет — const FVector BevelSize(GetBevelSize());
353 Объявляет — const FVector Scale(GetScaleSize());
357 Объявляет — static const FVector FrontNormal(-1, 0, 0);
358 Объявляет — const FVector FrontLeftLoc(-SegmentSize.X, -(SegmentSize.Y - BevelSize.Y), SegmentSize.Z - BevelSize.Z);
360 Объявляет — const FAvaShapeCachedVertex3D FrontLeft = CacheVertexCreate(FrontMesh, FrontLeftLoc * Scale, FrontNormal);
362 Объявляет — const FVector FrontRightLoc(-SegmentSize.X, SegmentSize.Y - BevelSize.Y, -(SegmentSize.Z - BevelSize.Z));
363 Объявляет — const FAvaShapeCachedVertex3D FrontRight = CacheVertexCreate(FrontMesh, FrontRightLoc * Scale, FrontNormal);
365 Вызывает AddVertex(FrontMesh, FrontLeft)
366 Вызывает AddVertex(FrontMesh, FrontRight)
367 Объявляет — const FVector TopRightLoc = FVector(-SegmentSize.X, SegmentSize.Y - BevelSize.Y, SegmentSize.Z - BevelSize.Z);
368 Объявляет — int32 TopRightIdx = AddVertexRaw(FrontMesh, TopRightLoc * Scale, FrontNormal);
370 Вызывает AddVertex(FrontMesh, FrontRight)
371 Вызывает AddVertex(FrontMesh, FrontLeft)
372 Объявляет — const FVector BottomLeftLoc = FVector(-SegmentSize.X, -(SegmentSize.Y - BevelSize.Y), -(SegmentSize.Z - BevelSize.Z));
373 Объявляет — int32 BottomLeftIdx = AddVertexRaw(FrontMesh, BottomLeftLoc * Scale, FrontNormal);
375 Если (BevelSizeRatio > 0)
377   Вызывает CreateBevelCorner(FrontMesh, FrontLeftLoc, TopRightLoc, FrontNormal, FrontLeft.Index, TopRightIdx, BevelSize, Scale, FVector(-SegmentSize.X, -SegmentSize.Y, SegmentSize.Z), FVector(-SegmentSize.X, SegmentSize.Y, SegmentSize.Z))
380   Вызывает CreateBevelCorner(FrontMesh, TopRightLoc, FrontRightLoc, FrontNormal, TopRightIdx, FrontRight.Index, BevelSize, Scale, FVector(-SegmentSize.X, SegmentSize.Y, SegmentSize.Z), FVector(-SegmentSize.X, SegmentSize.Y, -SegmentSize.Z))
383   Вызывает CreateBevelCorner(FrontMesh, FrontRightLoc, BottomLeftLoc, FrontNormal, FrontRight.Index, BottomLeftIdx, BevelSize, Scale, FVector(-SegmentSize.X, SegmentSize.Y, -SegmentSize.Z), FVector(-SegmentSize.X, -SegmentSize.Y, -SegmentSize.Z))
386   Вызывает CreateBevelCorner(FrontMesh, BottomLeftLoc, FrontLeftLoc, FrontNormal, BottomLeftIdx, FrontLeft.Index, BevelSize, Scale, FVector(-SegmentSize.X, -SegmentSize.Y, -SegmentSize.Z), FVector(-SegmentSize.X, -SegmentSize.Y, SegmentSize.Z))
390 Возвращает true
```

<a id="sym-846633"></a>

## UAvaShapeCubeDynamicMesh::GenerateBackMeshSections

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeCubeDynMesh.cpp, строка 393 · function

```
bool UAvaShapeCubeDynamicMesh::GenerateBackMeshSections(FAvaShapeMesh & BackMesh)
```

AST · строки 393–433

```
395 Объявляет — const FVector SegmentSize(GetSegmentSize());
396 Объявляет — const FVector BevelSize(GetBevelSize());
397 Объявляет — const FVector Scale(GetScaleSize());
401 Объявляет — static const FVector BackNormal(1, 0, 0);
402 Объявляет — const FVector BackLeftLoc(SegmentSize.X, -(SegmentSize.Y - BevelSize.Y), (SegmentSize.Z - BevelSize.Z));
403 Объявляет — const FAvaShapeCachedVertex3D BackLeft = CacheVertexCreate(BackMesh, BackLeftLoc * Scale, BackNormal);
404 Объявляет — const FVector BackRightLoc(SegmentSize.X, (SegmentSize.Y - BevelSize.Y), -(SegmentSize.Z - BevelSize.Z));
405 Объявляет — const FAvaShapeCachedVertex3D BackRight = CacheVertexCreate(BackMesh, BackRightLoc * Scale, BackNormal);
407 Вызывает AddVertex(BackMesh, BackLeft)
408 Объявляет — const FVector BackLeftLoc2(SegmentSize.X, (SegmentSize.Y - BevelSize.Y), (SegmentSize.Z - BevelSize.Z));
409 Объявляет — int32 BackLeftIdx = AddVertexRaw(BackMesh, BackLeftLoc2 * Scale, BackNormal);
410 Вызывает AddVertex(BackMesh, BackRight)
412 Вызывает AddVertex(BackMesh, BackRight)
413 Объявляет — const FVector BackRightLoc2(SegmentSize.X, -(SegmentSize.Y - BevelSize.Y), -(SegmentSize.Z - BevelSize.Z));
414 Объявляет — int32 BackRightIdx = AddVertexRaw(BackMesh, BackRightLoc2 * Scale, BackNormal);
415 Вызывает AddVertex(BackMesh, BackLeft)
417 Если (BevelSizeRatio > 0)
419   Вызывает CreateBevelCorner(BackMesh, BackLeftLoc2, BackLeftLoc, BackNormal, BackLeftIdx, BackLeft.Index, BevelSize, Scale, FVector(SegmentSize.X, SegmentSize.Y, SegmentSize.Z), FVector(SegmentSize.X, -SegmentSize.Y, SegmentSize.Z))
422   Вызывает CreateBevelCorner(BackMesh, BackLeftLoc, BackRightLoc2, BackNormal, BackLeft.Index, BackRightIdx, BevelSize, Scale, FVector(SegmentSize.X, -SegmentSize.Y, SegmentSize.Z), FVector(SegmentSize.X, -SegmentSize.Y, -SegmentSize.Z))
425   Вызывает CreateBevelCorner(BackMesh, BackRightLoc2, BackRightLoc, BackNormal, BackRightIdx, BackRight.Index, BevelSize, Scale, FVector(SegmentSize.X, -SegmentSize.Y, -SegmentSize.Z), FVector(SegmentSize.X, SegmentSize.Y, -SegmentSize.Z))
428   Вызывает CreateBevelCorner(BackMesh, BackRightLoc, BackLeftLoc2, BackNormal, BackRight.Index, BackLeftIdx, BevelSize, Scale, FVector(SegmentSize.X, SegmentSize.Y, -SegmentSize.Z), FVector(SegmentSize.X, SegmentSize.Y, SegmentSize.Z))
432 Возвращает true
```

<a id="sym-846634"></a>

## UAvaShapeCubeDynamicMesh::GenerateLeftMeshSections

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeCubeDynMesh.cpp, строка 435 · function

```
bool UAvaShapeCubeDynamicMesh::GenerateLeftMeshSections(FAvaShapeMesh & LeftMesh)
```

AST · строки 435–475

```
437 Объявляет — const FVector SegmentSize(GetSegmentSize());
438 Объявляет — const FVector BevelSize(GetBevelSize());
439 Объявляет — const FVector Scale(GetScaleSize());
443 Объявляет — static const FVector LeftNormal(0, -1, 0);
444 Объявляет — const FVector LeftLeftLoc((SegmentSize.X - BevelSize.X), -SegmentSize.Y, SegmentSize.Z - BevelSize.Z);
445 Объявляет — const FAvaShapeCachedVertex3D LeftLeft = CacheVertexCreate(LeftMesh, LeftLeftLoc * Scale, LeftNormal);
446 Объявляет — const FVector LeftRightLoc(-(SegmentSize.X - BevelSize.X), -SegmentSize.Y, -(SegmentSize.Z - BevelSize.Z));
447 Объявляет — const FAvaShapeCachedVertex3D LeftRight = CacheVertexCreate(LeftMesh, LeftRightLoc * Scale, LeftNormal);
449 Вызывает AddVertex(LeftMesh, LeftLeft)
450 Вызывает AddVertex(LeftMesh, LeftRight)
451 Объявляет — const FVector LeftRightLoc2(-(SegmentSize.X - BevelSize.X), -SegmentSize.Y, (SegmentSize.Z - BevelSize.Z));
452 Объявляет — int32 LeftRightIdx = AddVertexRaw(LeftMesh, LeftRightLoc2 * Scale, LeftNormal);
454 Вызывает AddVertex(LeftMesh, LeftRight)
455 Вызывает AddVertex(LeftMesh, LeftLeft)
456 Объявляет — const FVector LeftLeftLoc2((SegmentSize.X - BevelSize.X), -SegmentSize.Y, -(SegmentSize.Z - BevelSize.Z));
457 Объявляет — int32 LeftLeftIdx = AddVertexRaw(LeftMesh, LeftLeftLoc2 * Scale, LeftNormal);
459 Если (BevelSizeRatio > 0)
461   Вызывает CreateBevelCorner(LeftMesh, LeftLeftLoc, LeftRightLoc2, LeftNormal, LeftLeft.Index, LeftRightIdx, BevelSize, Scale, FVector(SegmentSize.X, -SegmentSize.Y, SegmentSize.Z), FVector(-SegmentSize.X, -SegmentSize.Y, SegmentSize.Z))
464   Вызывает CreateBevelCorner(LeftMesh, LeftRightLoc2, LeftRightLoc, LeftNormal, LeftRightIdx, LeftRight.Index, BevelSize, Scale, FVector(-SegmentSize.X, -SegmentSize.Y, SegmentSize.Z), FVector(-SegmentSize.X, -SegmentSize.Y, -SegmentSize.Z))
467   Вызывает CreateBevelCorner(LeftMesh, LeftRightLoc, LeftLeftLoc2, LeftNormal, LeftRight.Index, LeftLeftIdx, BevelSize, Scale, FVector(-SegmentSize.X, -SegmentSize.Y, -SegmentSize.Z), FVector(SegmentSize.X, -SegmentSize.Y, -SegmentSize.Z))
470   Вызывает CreateBevelCorner(LeftMesh, LeftLeftLoc2, LeftLeftLoc, LeftNormal, LeftLeftIdx, LeftLeft.Index, BevelSize, Scale, FVector(SegmentSize.X, -SegmentSize.Y, -SegmentSize.Z), FVector(SegmentSize.X, -SegmentSize.Y, SegmentSize.Z))
474 Возвращает true
```

<a id="sym-846635"></a>

## UAvaShapeCubeDynamicMesh::GenerateRightMeshSections

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeCubeDynMesh.cpp, строка 477 · function

```
bool UAvaShapeCubeDynamicMesh::GenerateRightMeshSections(FAvaShapeMesh & RightMesh)
```

AST · строки 477–517

```
479 Объявляет — const FVector SegmentSize(GetSegmentSize());
480 Объявляет — const FVector BevelSize(GetBevelSize());
481 Объявляет — const FVector Scale(GetScaleSize());
485 Объявляет — static const FVector RightNormal(0, 1, 0);
486 Объявляет — const FVector RightLeftLoc((SegmentSize.X - BevelSize.X), SegmentSize.Y, (SegmentSize.Z - BevelSize.Z));
487 Объявляет — const FAvaShapeCachedVertex3D RightLeft = CacheVertexCreate(RightMesh, RightLeftLoc * Scale, RightNormal);
488 Объявляет — const FVector RightRightLoc(-(SegmentSize.X - BevelSize.X), SegmentSize.Y, -(SegmentSize.Z - BevelSize.Z));
489 Объявляет — const FAvaShapeCachedVertex3D RightRight = CacheVertexCreate(RightMesh, RightRightLoc * Scale, RightNormal);
491 Вызывает AddVertex(RightMesh, RightLeft)
492 Объявляет — const FVector RightLeftLoc2(-(SegmentSize.X - BevelSize.X), SegmentSize.Y, (SegmentSize.Z - BevelSize.Z));
493 Объявляет — int32 RightLeftIdx = AddVertexRaw(RightMesh, RightLeftLoc2 * Scale, RightNormal);
494 Вызывает AddVertex(RightMesh, RightRight)
496 Вызывает AddVertex(RightMesh, RightRight)
497 Объявляет — const FVector RightRightLoc2((SegmentSize.X - BevelSize.X), SegmentSize.Y, -(SegmentSize.Z - BevelSize.Z));
498 Объявляет — int32 RightRightIdx = AddVertexRaw(RightMesh, RightRightLoc2 * Scale, RightNormal);
499 Вызывает AddVertex(RightMesh, RightLeft)
501 Если (BevelSizeRatio > 0)
503   Вызывает CreateBevelCorner(RightMesh, RightLeftLoc2, RightLeftLoc, RightNormal, RightLeftIdx, RightLeft.Index, BevelSize, Scale, FVector(-SegmentSize.X, SegmentSize.Y, SegmentSize.Z), FVector(SegmentSize.X, SegmentSize.Y, SegmentSize.Z))
506   Вызывает CreateBevelCorner(RightMesh, RightLeftLoc, RightRightLoc2, RightNormal, RightLeft.Index, RightRightIdx, BevelSize, Scale, FVector(SegmentSize.X, SegmentSize.Y, SegmentSize.Z), FVector(SegmentSize.X, SegmentSize.Y, -SegmentSize.Z))
509   Вызывает CreateBevelCorner(RightMesh, RightRightLoc2, RightRightLoc, RightNormal, RightRightIdx, RightRight.Index, BevelSize, Scale, FVector(SegmentSize.X, SegmentSize.Y, -SegmentSize.Z), FVector(-SegmentSize.X, SegmentSize.Y, -SegmentSize.Z))
512   Вызывает CreateBevelCorner(RightMesh, RightRightLoc, RightLeftLoc2, RightNormal, RightRight.Index, RightLeftIdx, BevelSize, Scale, FVector(-SegmentSize.X, SegmentSize.Y, -SegmentSize.Z), FVector(-SegmentSize.X, SegmentSize.Y, SegmentSize.Z))
516 Возвращает true
```

<a id="sym-846636"></a>

## UAvaShapeCubeDynamicMesh::CreateFaceUVs

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeCubeDynMesh.cpp, строка 519 · function

```
bool UAvaShapeCubeDynamicMesh::CreateFaceUVs(FAvaShapeMesh & InMesh,FAvaShapeMaterialUVParameters & InUseParams,FRotator ProjectionRot,FVector2D UVScale,FVector2D UVOffset)
```

AST · строки 519–524

```
521 Объявляет — const FVector2D Size = UVScale * Segment;
522 Возвращает ApplyUVsPlanarProjection(InMesh, ProjectionRot, Size) && ApplyUVsTransform(InMesh, InUseParams, UVScale, UVOffset, 0.f)
```

<a id="sym-846637"></a>

## UAvaShapeCubeDynamicMesh::CreateUVs

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeCubeDynMesh.cpp, строка 526 · function

```
bool UAvaShapeCubeDynamicMesh::CreateUVs(FAvaShapeMesh & InMesh,FAvaShapeMaterialUVParameters & InParams)
```

AST · строки 526–550

```
528 Если (InMesh.Vertices.Num() == 0)
530   Возвращает false
533 Выбор ветви — switch (InMesh.GetMeshIndex())
535   Ветка MESH_INDEX_PRIMARY
536     Возвращает CreateFaceUVs(InMesh, InParams, FRotator(0, 90, 90), FVector2D(Size3D.Y, Size3D.Z), FVector2D(0.5, 0.5))
537   Ветка MESH_INDEX_TOP
538     Возвращает CreateFaceUVs(InMesh, InParams, FRotator(0, 0, 0), FVector2D(Size3D.X, Size3D.Y), FVector2D(0.5, 0.5))
539   Ветка MESH_INDEX_BOTTOM
540     Возвращает CreateFaceUVs(InMesh, InParams, FRotator(180, 0, 0), FVector2D(Size3D.X, Size3D.Y), FVector2D(0.5, 0.5))
541   Ветка MESH_INDEX_BACK
542     Возвращает CreateFaceUVs(InMesh, InParams, FRotator(0, -90, 90), FVector2D(Size3D.Y, Size3D.Z), FVector2D(0.5, 0.5))
543   Ветка MESH_INDEX_LEFT
544     Возвращает CreateFaceUVs(InMesh, InParams, FRotator(180, 0, -90), FVector2D(Size3D.X, Size3D.Z), FVector2D(0.5, 0.5))
545   Ветка MESH_INDEX_RIGHT
546     Возвращает CreateFaceUVs(InMesh, InParams, FRotator(0, 0, 90), FVector2D(Size3D.X, Size3D.Z), FVector2D(0.5, 0.5))
547   Ветка default
548     Возвращает false
```

<a id="sym-846638"></a>

## UAvaShapeCubeDynamicMesh::CreateMesh

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeCubeDynMesh.cpp, строка 552 · function

```
bool UAvaShapeCubeDynamicMesh::CreateMesh(FAvaShapeMesh & InMesh)
```

AST · строки 552–576

```
554 Если (!Super::CreateMesh(InMesh))
556   Возвращает false
559 Выбор ветви — switch (InMesh.GetMeshIndex())
561   Ветка MESH_INDEX_PRIMARY
562     Возвращает GenerateFrontMeshSections(InMesh)
563   Ветка MESH_INDEX_TOP
564     Возвращает GenerateTopMeshSections(InMesh)
565   Ветка MESH_INDEX_BOTTOM
566     Возвращает GenerateBottomMeshSections(InMesh)
567   Ветка MESH_INDEX_BACK
568     Возвращает GenerateBackMeshSections(InMesh)
569   Ветка MESH_INDEX_LEFT
570     Возвращает GenerateLeftMeshSections(InMesh)
571   Ветка MESH_INDEX_RIGHT
572     Возвращает GenerateRightMeshSections(InMesh)
573   Ветка default
574     Возвращает false
```

<a id="sym-846639"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 46 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogAvaDynamicMesh,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-846640"></a>

## UE::Private::AvaShape::EditMesh

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 53 · function

```
bool UE::Private::AvaShape::EditMesh(const UAvaShapeDynamicMeshBase * InContext,const TFunctionRef<void (FDynamicMesh3 &)> & InFunctor,EDynamicMeshChangeType InChangeType=EDynamicMeshChangeType::GeneralEdit,EDynamicMeshAttributeChangeFlags InAttributeChangeType=EDynamicMeshAttributeChangeFlags::Unknown)
```

AST с фрагментами · строки 53–68

```
55 Вызывает checkf(!!InContext, TEXT("Invalid shape context provided to edit mesh"))
57 Если (UDynamicMeshComponent* MeshComponent = InContext->GetShapeMeshComponent())
59   Если (UDynamicMesh* Mesh = MeshComponent->GetDynamicMesh())
61     Объявляет — const bool bSkipBroadcastChangeEvents = true;
62     Вызывает Mesh->EditMesh(InFunctor, InChangeType, InAttributeChangeType, bSkipBroadcastChangeEvents)
63     Возвращает true
67 Возвращает false
```

<a id="sym-846641"></a>

## UAvaShapeDynamicMeshBase::UAvaShapeDynamicMeshBase

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 71 · function

```
UAvaShapeDynamicMeshBase::UAvaShapeDynamicMeshBase(const FLinearColor & InVertexColor,float InUniformScaledSize,bool bInAllowEditSize)
```

AST · строки 71–90

```
72 Инициализирует — : bAllowEditSize(bInAllowEditSize) , UniformScaledSize(InUniformScaledSize) , bUsePrimaryMaterialEverywhere(true) , bMeshRegistered(false) , bInCreateMode(false) , bAllMeshDirty(true) , bAnyMeshDirty(bAllMeshDirty) , bVerticesDirty(false)
81 Если (!IsTemplate())
83   Ветка препроцессора — #if WITH_EDITOR
84     Вызывает FEditorDelegates::OnApplyObjectToActor.AddUObject(this, &UAvaShapeDynamicMeshBase::OnAssetDropped)
87   Вызывает FAvaShapeParametricMaterial::OnMaterialChanged().AddUObject(this, &UAvaShapeDynamicMeshBase::OnParametricMaterialChanged)
88   Вызывает FAvaShapeParametricMaterial::OnMaterialParameterChanged().AddUObject(this, &UAvaShapeDynamicMeshBase::OnParametricMaterialParameterChanged)
```

<a id="sym-846642"></a>

## UAvaShapeDynamicMeshBase::GetMaterialType

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 92 · function

```
EMaterialType UAvaShapeDynamicMeshBase::GetMaterialType(int32 InMeshIndex)
```

AST · строки 92–100

```
94 Если (const FAvaShapeMeshData* MeshData = GetMeshData(InMeshIndex))
96   Возвращает MeshData->MaterialType
99 Возвращает EMaterialType::Default
```

<a id="sym-846643"></a>

## UAvaShapeDynamicMeshBase::SetMaterialType

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 102 · function

```
void UAvaShapeDynamicMeshBase::SetMaterialType(int32 InMeshIndex,EMaterialType InType)
```

AST · строки 102–109

```
104 Если (FAvaShapeMeshData* MeshData = GetMeshData(InMeshIndex))
106   Записывает в MeshData->MaterialType значение InType
107   Вызывает OnMaterialTypeChanged(InMeshIndex)
```

<a id="sym-846644"></a>

## UAvaShapeDynamicMeshBase::IsMaterialType

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 111 · function

```
bool UAvaShapeDynamicMeshBase::IsMaterialType(int32 MeshIndex,EMaterialType Type)
```

AST · строки 111–114

```
113 Возвращает GetMaterialType(MeshIndex) == Type
```

<a id="sym-846645"></a>

## UAvaShapeDynamicMeshBase::SetupMeshes

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 116 · function

```
void UAvaShapeDynamicMeshBase::SetupMeshes()
```

AST · строки 116–155

```
118 Если (!bMeshRegistered)
121   Записывает в bMeshRegistered значение true
123   Если (MeshDatas.IsEmpty())
126     Вызывает MeshDatas.Empty()
129     Объявляет — FAvaShapeMeshData PrimaryMeshData(MESH_INDEX_PRIMARY, TEXT("Primary"), true);
130     Вызывает RegisterMesh(PrimaryMeshData)
133     Вызывает RegisterMeshes()
135     Объявляет — const bool bSetPrimaryMaterial = bUsePrimaryMaterialEverywhere;
136     Объявляет — const bool bIs2DShape = IsA<UAvaShape2DDynMeshBase>();
137     Перебор — for (const int32& MeshIdx : GetMeshesIndexes())
139       Объявляет — FAvaShapeMeshData* MeshData = GetMeshData(MeshIdx);
142       Вызывает MeshData->ParametricMaterial.SetTranslucency(bIs2DShape ? EAvaShapeParametricMaterialTranslucency::Enabled : EAvaShapeParametricMaterialTranslucency::Auto)
143       Вызывает OnMaterialChanged(MeshIdx)
146     Записывает в bUsePrimaryMaterialEverywhere значение bSetPrimaryMaterial
150   Вызывает OnUsePrimaryMaterialEverywhereChanged()
153   Вызывает OnRegisteredMeshes()
```

<a id="sym-846646"></a>

## UAvaShapeDynamicMeshBase::RefreshParametricMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 157 · function

```
void UAvaShapeDynamicMeshBase::RefreshParametricMaterial()
```

AST · строки 157–173

```
159 Если (bUsePrimaryMaterialEverywhere)
161   Вызывает OnParametricMaterialChanged(MESH_INDEX_PRIMARY)
163 Иначе
165   Перебор — for (const int32 Index : GetMeshesIndexes())
167     Если (IsMaterialType(Index, EMaterialType::Parametric))
169       Вызывает OnParametricMaterialChanged(Index)
```

<a id="sym-846647"></a>

## UAvaShapeDynamicMeshBase::SetAlignmentSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 175 · function

```
bool UAvaShapeDynamicMeshBase::SetAlignmentSize(AActor * InActor,const FVector & InSizeMultiplier)
```

AST · строки 175–186

```
177 Если (const AAvaShapeActor* ShapeActor = Cast<AAvaShapeActor>(InActor))
179   Если (UAvaShapeDynamicMeshBase* DynMesh = ShapeActor->GetDynamicMesh())
181     Вызывает DynMesh->SetSize3D(DynMesh->GetSize3D() * InSizeMultiplier)
185 Возвращает false
```

<a id="sym-846648"></a>

## UAvaShapeDynamicMeshBase::OnRegister

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 188 · function

```
void UAvaShapeDynamicMeshBase::OnRegister()
```

AST · строки 188–196

```
190 Вызывает Super::OnRegister()
192 Если (bAnyMeshDirty)
194   Вызывает RequestUpdate()
```

<a id="sym-846649"></a>

## UAvaShapeDynamicMeshBase::OnComponentCreated

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 198 · function

```
void UAvaShapeDynamicMeshBase::OnComponentCreated()
```

AST · строки 198–203

```
200 Вызывает Super::OnComponentCreated()
202 Вызывает SetupMeshes()
```

<a id="sym-846650"></a>

## UAvaShapeDynamicMeshBase::PostLoad

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 205 · function

```
void UAvaShapeDynamicMeshBase::PostLoad()
```

AST · строки 205–251

```
207 Вызывает Super::PostLoad()
209 Объявляет — AActor* ShapeActor = GetOwner();
210 Если (!IsValid(ShapeActor))
212   Завершает вызов без значения
215 Объявляет — UDynamicMeshComponent* ShapeComponent = GetShapeMeshComponent();
216 Если (!IsValid(ShapeComponent))
218   Завершает вызов без значения
221 Объявляет — const bool bSetPrimaryMaterial = bUsePrimaryMaterialEverywhere;
222 Перебор — for (TPair<int32, FAvaShapeMeshData>& MeshData : MeshDatas)
224   Если (MeshData.Value.MaterialType != EMaterialType::Parametric)
226     Переходит к следующей итерации — continue;
230   Если (IsValid(MeshData.Value.ParametricMaterial.GetMaterial()))
232     Вызывает SetMaterialDirect(MeshData.Key, MeshData.Value.ParametricMaterial.GetMaterial())
233     Переходит к следующей итерации — continue;
236   Объявляет — UMaterialInstanceDynamic* ShapeMID = Cast<UMaterialInstanceDynamic>(ShapeComponent->GetMaterial(MeshData.Key));
239   Если (ShapeMID && ShapeMID->GetMaterial() == MeshData.Value.ParametricMaterial.GetDefaultMaterial())
241     Вызывает MeshData.Value.ParametricMaterial.SetMaterial(ShapeMID)
246   Вызывает SetMaterialDirect(MeshData.Key, MeshData.Value.ParametricMaterial.GetOrCreateMaterial(ShapeActor))
249 Записывает в bUsePrimaryMaterialEverywhere значение bSetPrimaryMaterial
250 Вызывает OnUsePrimaryMaterialEverywhereChanged()
```

<a id="sym-846651"></a>

## UAvaShapeDynamicMeshBase::OnComponentDestroyed

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 253 · function

```
void UAvaShapeDynamicMeshBase::OnComponentDestroyed(bool bDestroyingHierarchy)
```

AST · строки 253–264

```
255 Вызывает Super::OnComponentDestroyed(bDestroyingHierarchy)
257 Если (UDynamicMeshComponent* MeshComponent = GetShapeMeshComponent())
259   Вызывает MeshComponent->TransformUpdated.RemoveAll(this)
262 Вызывает FAvaShapeParametricMaterial::OnMaterialChanged().RemoveAll(this)
263 Вызывает FAvaShapeParametricMaterial::OnMaterialParameterChanged().RemoveAll(this)
```

<a id="sym-846652"></a>

## UAvaShapeDynamicMeshBase::ToggleGizmo_Implementation

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 266 · function

```
void UAvaShapeDynamicMeshBase::ToggleGizmo_Implementation(const UAvaGizmoComponent * InGizmoComponent,const bool bShowAsGizmo)
```

AST · строки 266–313

```
270 Объявляет — auto ForEachMeshData = [this](TUniqueFunction<void(FAvaShapeMeshData*, const int32)>&& InFunc) { for (const int32& MeshIdx : GetMeshesIndexes()) { if (FAvaShapeMeshData* MeshData = GetMeshData(MeshIdx)) { InFunc(MeshData, MeshIdx); } } };
281 Если (!bShowAsGizmo)
283   Ветка препроцессора — #if WITH_EDITOR
284     Вызывает ForEachMeshData([this](FAvaShapeMeshData* InMeshData, const int32 InMeshIdx) { // Restore non-gizmo settings if (const FAvaShapeMeshData* StoredMeshData = NonGizmoMeshData.Find(InMeshIdx)) { InMeshData->MaterialType = StoredMeshData->MaterialType; } })
295 Иначе
298   Если (UMaterialInterface* GizmoMaterial = InGizmoComponent->GetMaterial())
300     Вызывает ForEachMeshData([this, GizmoMaterial](FAvaShapeMeshData* InMeshData, const int32 InMeshIdx) { #if WITH_EDITORONLY_DATA // Store existing settings (if in editor) NonGizmoMeshData.FindOrAdd(InMeshIdx).MaterialType = InMeshData->MaterialType; #endif // Set from GizmoComponent InMeshData->MaterialType = EMaterialType::Asset; SetMaterialDirect(InMeshIdx, GizmoMaterial); })
```

<a id="sym-846653"></a>

## UAvaShapeDynamicMeshBase::ToggleGizmo_Implementation::__anone6a55e4b0102

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 271 · function

```
UAvaShapeDynamicMeshBase::ToggleGizmo_Implementation::__anone6a55e4b0102(TUniqueFunction<void(FAvaShapeMeshData*, const int32)>&& InFunc)
```

Лямбда AST · строки 271–279

```
270 Захват лямбды — [this]
272 Перебор — for (const int32& MeshIdx : GetMeshesIndexes())
274   Если (FAvaShapeMeshData* MeshData = GetMeshData(MeshIdx))
276     Вызывает InFunc(MeshData, MeshIdx)
```

<a id="sym-846654"></a>

## UAvaShapeDynamicMeshBase::ToggleGizmo_Implementation::__anone6a55e4b0202

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 285 · function

```
UAvaShapeDynamicMeshBase::ToggleGizmo_Implementation::__anone6a55e4b0202(FAvaShapeMeshData* InMeshData, const int32 InMeshIdx)
```

Лямбда AST · строки 285–291

```
284 Захват лямбды — [this]
287 Если (const FAvaShapeMeshData* StoredMeshData = NonGizmoMeshData.Find(InMeshIdx))
289   Записывает в InMeshData->MaterialType значение StoredMeshData->MaterialType
```

<a id="sym-846655"></a>

## UAvaShapeDynamicMeshBase::ToggleGizmo_Implementation::__anone6a55e4b0302

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 301 · function

```
UAvaShapeDynamicMeshBase::ToggleGizmo_Implementation::__anone6a55e4b0302(FAvaShapeMeshData* InMeshData, const int32 InMeshIdx)
```

Лямбда AST · строки 301–310

```
300 Захват лямбды — [this, GizmoMaterial]
302 Ветка препроцессора — #if WITH_EDITORONLY_DATA
304   Записывает в NonGizmoMeshData.FindOrAdd(InMeshIdx).MaterialType значение InMeshData->MaterialType
308 Записывает в InMeshData->MaterialType значение EMaterialType::Asset
309 Вызывает SetMaterialDirect(InMeshIdx, GizmoMaterial)
```

<a id="sym-846656"></a>

## UAvaShapeDynamicMeshBase::UpdateMesh

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 315 · function

```
void UAvaShapeDynamicMeshBase::UpdateMesh(const FMeshUpdateContext & InUpdateContext)
```

AST с фрагментами · строки 315–345

```
317 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UAvaShapeDynamicMeshBase::UpdateMesh)
319 Записывает в MeshUpdateContext значение InUpdateContext
320 Операция — ON_SCOPE_EXIT { MeshUpdateContext.Reset(); }
325 Вызывает RestoreCachedMesh(/** Reset */true)
327 Объявляет — bool bUpdateMesh = GenerateMesh();
329 Вызывает UpdateVertices()
332 Вызывает ApplyMeshSectionChanges()
334 Обновляет bUpdateMesh операцией |= с GenerateUV()
336 Если (bUpdateMesh)
338   Вызывает GenerateTangents()
342 Вызывает ApplyMeshSectionChanges()
344 Вызывает SaveCachedMesh()
```

<a id="sym-846657"></a>

## UAvaShapeDynamicMeshBase::OffsetActorToAlign

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 347 · function

```
void UAvaShapeDynamicMeshBase::OffsetActorToAlign()
```

AST · строки 347–367

```
350 Если (bHasNewMeshRegenWorldLocation)
352   Записывает в bHasNewMeshRegenWorldLocation значение false
354   Объявляет — AActor* OwningActor = GetOwner();
355   Объявляет — const FVector Delta = MeshRegenWorldLocation - OwningActor->GetRootComponent()->GetComponentLocation();
357   Ветка препроцессора — #if WITH_EDITOR
358     Вызывает FActorElementEditorViewportInteractionCustomization::ApplyDeltaToActor( OwningActor, true, &Delta, nullptr, nullptr, FVector::ZeroVector, FInputDeviceState() )
362     Ветка препроцессора — #else
363       Вызывает OwningActor->ApplyWorldOffset(Delta, false)
365   Записывает в MeshRegenWorldLocation значение FVector::ZeroVector
```

<a id="sym-846658"></a>

## UAvaShapeDynamicMeshBase::PreUpdateMesh

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 369 · function

```
void UAvaShapeDynamicMeshBase::PreUpdateMesh()
```

AST · строки 369–392

```
371 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UAvaShapeDynamicMeshBase::PreUpdateMesh_GameThread)
373 Если (!bAllMeshDirty && !bAnyMeshDirty)
375   Завершает вызов без значения
378 Если (UDynamicMeshComponent* DynamicMeshComponent = GetShapeMeshComponent())
380   Если (UDynamicMesh* DynamicMesh = DynamicMeshComponent->GetDynamicMesh())
382     Вызывает DynamicMesh->OnPreMeshChanged().Broadcast(DynamicMesh, FDynamicMeshChangeInfo())
386 Вызывает SetupMeshes()
388 Если (!IsDynamicMeshInitialized())
390   Вызывает InitializeDynamicMesh()
```

<a id="sym-846659"></a>

## UAvaShapeDynamicMeshBase::PostUpdateMesh

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 394 · function

```
void UAvaShapeDynamicMeshBase::PostUpdateMesh()
```

AST · строки 394–439

```
396 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UAvaShapeDynamicMeshBase::PostUpdateMesh)
397 Вызывает OffsetActorToAlign()
399 Если (UDynamicMeshComponent* MeshComponent = GetShapeMeshComponent())
401   Объявляет — int32 MeshIndex = INDEX_NONE;
402   Объявляет — UMaterialInterface* MeshMaterial;
404   Объявляет — auto UpdateBaseMaterial = [MeshComponent, &MeshIndex, &MeshMaterial]() { check(MeshIndex >= 0); if (MeshIndex >= MeshComponent->BaseMaterials.Num()) { MeshComponent->BaseMaterials.SetNum(MeshIndex + 1, EAllowShrinking::No); } MeshComponent->BaseMaterials[MeshIndex] = MeshMaterial; };
414   Перебор — for (const TPair<int32, FAvaShapeMeshData>& MeshData : MeshDatas)
416     Объявляет — const FAvaShapeMesh& ShapeMesh = MeshData.Value.Mesh;
417     Записывает в MeshIndex значение ShapeMesh.GetMeshIndex()
418     Записывает в MeshMaterial значение GetMaterial(ShapeMesh.GetMeshIndex())
419     Вызывает UpdateBaseMaterial()
422   Объявляет — UE::ActorModifierCore::FRenderStateDirtyReasonScope Scope(UE::ActorModifierCore::ERenderStateDirtyReason::Material | UE::ActorModifierCore::ERenderStateDirtyReason::Geometry);
424   Если (MeshIndex != INDEX_NONE)
427     Вызывает MeshComponent->SetMaterial(MeshIndex, MeshMaterial)
431   Если (UDynamicMesh* Mesh = MeshComponent->GetDynamicMesh())
433     Вызывает Mesh->OnMeshChanged().Broadcast(Mesh, FDynamicMeshChangeInfo())
436   Записывает в MeshUpdateStatus значение EAvaDynamicMeshUpdateState::UpToDate
437   Вызывает OnMeshUpdateFinished()
```

<a id="sym-846660"></a>

## UAvaShapeDynamicMeshBase::PostUpdateMesh::__anone6a55e4b0402

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 405 · function

```
UAvaShapeDynamicMeshBase::PostUpdateMesh::__anone6a55e4b0402()
```

Лямбда AST · строки 405–412

```
404 Захват лямбды — [MeshComponent, &MeshIndex, &MeshMaterial]
406 Вызывает check(MeshIndex >= 0)
407 Если (MeshIndex >= MeshComponent->BaseMaterials.Num())
409   Вызывает MeshComponent->BaseMaterials.SetNum(MeshIndex + 1, EAllowShrinking::No)
411 Записывает в MeshComponent->BaseMaterials[MeshIndex] значение MeshMaterial
```

<a id="sym-846661"></a>

## UAvaShapeDynamicMeshBase::ApplyMeshSectionChanges

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 441 · function

```
void UAvaShapeDynamicMeshBase::ApplyMeshSectionChanges()
```

AST · строки 441–451

```
443 Перебор — for (const int32 MeshIndex : GetMeshesIndexes())
445   Объявляет — FAvaShapeMesh* Mesh = GetMesh(MeshIndex);
446   Если (Mesh->bUpdateRequired)
448     Вызывает OnMeshSectionUpdated(*Mesh)
```

<a id="sym-846662"></a>

## UAvaShapeDynamicMeshBase::RunUpdate

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 453 · function

```
void UAvaShapeDynamicMeshBase::RunUpdate()
```

AST · строки 453–503

```
455 Если (MeshUpdateStatus == EAvaDynamicMeshUpdateState::UpdateInProgress)
457   Завершает вызов без значения
460 Если (MeshUpdateStatus != EAvaDynamicMeshUpdateState::UpdateRequired)
462   Завершает вызов без значения
465 Записывает в MeshUpdateStatus значение EAvaDynamicMeshUpdateState::UpdateInProgress
467 Объявляет — auto ExecUpdate = [this](float=0.f)->bool { if (GetShapeMeshComponent()) { PreUpdateMesh(); const FMeshUpdateContext UpdateContext { .bParallel = false }; UpdateMesh(UpdateContext); PostUpdateMesh(); } else { MeshUpdateStatus = EAvaDynamicMeshUpdateState::UpdateRequired; } return false; };
488 Если (GetRunAsync())
490   Если (UAvaShapeBuildSystem* const BuildSystem = UAvaShapeBuildSystem::FindBuildSystem(this))
492     Вызывает BuildSystem->QueueShapeBuild(this)
494   Иначе
496     Вызывает GetTicker().AddTicker(FTickerDelegate::CreateWeakLambda(this, ExecUpdate))
499 Иначе
501   Вызывает ExecUpdate()
```

<a id="sym-846663"></a>

## UAvaShapeDynamicMeshBase::RunUpdate::__anone6a55e4b0502

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 468 · function

```
bool UAvaShapeDynamicMeshBase::RunUpdate::__anone6a55e4b0502(float=0.f)
```

Лямбда AST · строки 468–486

```
467 Захват лямбды — [this]
469 Если (GetShapeMeshComponent())
471   Вызывает PreUpdateMesh()
473   Объявляет — const FMeshUpdateContext UpdateContext { .bParallel = false };
477   Вызывает UpdateMesh(UpdateContext)
479   Вызывает PostUpdateMesh()
481 Иначе
483   Записывает в MeshUpdateStatus значение EAvaDynamicMeshUpdateState::UpdateRequired
485 Возвращает false
```

<a id="sym-846664"></a>

## UAvaShapeDynamicMeshBase::RequestUpdate

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 505 · function

```
void UAvaShapeDynamicMeshBase::RequestUpdate()
```

AST · строки 505–513

```
508 Если (MeshUpdateStatus == EAvaDynamicMeshUpdateState::UpToDate)
510   Записывает в MeshUpdateStatus значение EAvaDynamicMeshUpdateState::UpdateRequired
511   Вызывает RunUpdate()
```

<a id="sym-846665"></a>

## UAvaShapeDynamicMeshBase::GetShapeActor

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 515 · function

```
AAvaShapeActor * UAvaShapeDynamicMeshBase::GetShapeActor() const
```

AST · строки 515–518

```
517 Возвращает Cast<AAvaShapeActor>(GetOuter())
```

<a id="sym-846666"></a>

## UAvaShapeDynamicMeshBase::GetShapeMeshComponent

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 520 · function

```
UDynamicMeshComponent * UAvaShapeDynamicMeshBase::GetShapeMeshComponent() const
```

AST · строки 520–540

```
522 Объявляет — UDynamicMeshComponent* ShapeMeshComponent = CachedComponent.Get();
525 Если (!ShapeMeshComponent && !MeshUpdateContext.IsSet())
527   Если (const AAvaShapeActor* ShapeActor = GetShapeActor())
529     Записывает в ShapeMeshComponent значение ShapeActor->GetShapeMeshComponent()
530     Если (ShapeMeshComponent)
532       Объявляет — UAvaShapeDynamicMeshBase* const MutableThis = const_cast<UAvaShapeDynamicMeshBase*>(this);
533       Записывает в MutableThis->CachedComponent значение ShapeMeshComponent
534       Вызывает MutableThis->InitializeDynamicMesh()
539 Возвращает ShapeMeshComponent
```

<a id="sym-846667"></a>

## UAvaShapeDynamicMeshBase::GetMeshName

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 542 · function

```
const FString & UAvaShapeDynamicMeshBase::GetMeshName() const
```

Границы Ctags · строки 542–546

```
544 Объявляет — static FString MeshName = TEXT("BaseMesh");
545 Возвращает MeshName
```

<a id="sym-846668"></a>

## UAvaShapeDynamicMeshBase::SetSize2D

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 548 · function

```
void UAvaShapeDynamicMeshBase::SetSize2D(const FVector2D & InSize2D)
```

AST · строки 548–559

```
550 Если (!bAllowEditSize)
552   Завершает вызов без значения
555 Объявляет — FVector Size3D = GetSize3D();
556 Записывает в Size3D.Y значение InSize2D.X
557 Записывает в Size3D.Z значение InSize2D.Y
558 Вызывает SetSize3D(Size3D)
```

<a id="sym-846669"></a>

## UAvaShapeDynamicMeshBase::GetSize2D

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 561 · function

```
FVector2D UAvaShapeDynamicMeshBase::GetSize2D() const
```

AST · строки 561–565

```
563 Объявляет — const FVector Size3D = GetSize3D();
564 Возвращает FVector2D(Size3D.Y, Size3D.Z)
```

<a id="sym-846670"></a>

## UAvaShapeDynamicMeshBase::IsMeshSectionVisible

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 567 · function

```
bool UAvaShapeDynamicMeshBase::IsMeshSectionVisible(int32 InIndex) const
```

AST · строки 567–575

```
569 Если (const FAvaShapeMeshData* MeshData = GetMeshData(InIndex))
571   Возвращает MeshData->bMeshVisible
574 Возвращает false
```

<a id="sym-846671"></a>

## UAvaShapeDynamicMeshBase::SetUsePrimaryMaterialEverywhere

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 577 · function

```
void UAvaShapeDynamicMeshBase::SetUsePrimaryMaterialEverywhere(bool bInUse)
```

AST · строки 577–586

```
579 Если (bUsePrimaryMaterialEverywhere == bInUse)
581   Завершает вызов без значения
584 Записывает в bUsePrimaryMaterialEverywhere значение bInUse
585 Вызывает OnUsePrimaryMaterialEverywhereChanged()
```

<a id="sym-846672"></a>

## UAvaShapeDynamicMeshBase::SetUniformScaledSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 588 · function

```
void UAvaShapeDynamicMeshBase::SetUniformScaledSize(float InSize)
```

AST · строки 588–597

```
590 Если (UniformScaledSize == InSize)
592   Завершает вызов без значения
595 Записывает в UniformScaledSize значение InSize
596 Вызывает OnScaledSizeChanged()
```

<a id="sym-846673"></a>

## UAvaShapeDynamicMeshBase::OnUsePrimaryMaterialEverywhereChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 599 · function

```
void UAvaShapeDynamicMeshBase::OnUsePrimaryMaterialEverywhereChanged()
```

AST · строки 599–655

```
601 Если (!IsValidMeshIndex(MESH_INDEX_PRIMARY))
603   Завершает вызов без значения
606 Если (bUsePrimaryMaterialEverywhere)
609   Объявляет — const EMaterialType PrimaryMaterialType = GetMaterialType(MESH_INDEX_PRIMARY);
610   Объявляет — const FAvaShapeParametricMaterial PrimaryParametricMaterial = GetParametricMaterial(MESH_INDEX_PRIMARY);
612   Объявляет — const TSet<int32> Keys = GetMeshesIndexes();
614   Перебор — for (const int32 MeshIndex : Keys)
616     Если (MeshIndex == MESH_INDEX_PRIMARY)
618       Переходит к следующей итерации — continue;
621     Объявляет — FAvaShapeMeshData* MeshData = GetMeshData(MeshIndex);
622     Записывает в MeshData->MaterialType значение PrimaryMaterialType
623     Если (PrimaryMaterialType == EMaterialType::Parametric)
625       Записывает в MeshData->ParametricMaterial значение PrimaryParametricMaterial
627     Записывает в MeshData->bUsesPrimaryMaterialParams значение true
628     Вызывает SetMaterialDirect(MeshIndex, GetMaterial(MESH_INDEX_PRIMARY))
631 Иначе
633   Объявляет — const TSet<int32> Keys = GetMeshesIndexes();
635   Перебор — for (const int32 MeshIndex : Keys)
637     Если (MeshIndex == MESH_INDEX_PRIMARY)
639       Переходит к следующей итерации — continue;
642     Объявляет — FAvaShapeMeshData* MeshData = GetMeshData(MeshIndex);
643     Записывает в MeshData->bUsesPrimaryMaterialParams значение false
646     Если (GetParametricMaterialPtr(MESH_INDEX_PRIMARY)->IsParametricMaterial(GetMaterial(MeshIndex)))
648       Записывает в MeshData->MaterialType значение EMaterialType::Parametric
649       Записывает в MeshData->Material значение MeshData->ParametricMaterial.GetOrCreateMaterial(GetOwner())
652     Вызывает OnMaterialChanged(MeshIndex)
```

<a id="sym-846674"></a>

## UAvaShapeDynamicMeshBase::OnMeshTransformChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 657 · function

```
void UAvaShapeDynamicMeshBase::OnMeshTransformChanged(USceneComponent * InComponent,EUpdateTransformFlags InTransformFlags,ETeleportType InTeleport)
```

AST · строки 657–676

```
663 Объявляет — const bool bIsZeroScaled = FMath::IsNearlyZero(InComponent->GetComponentScale().GetMin(), UE_KINDA_SMALL_NUMBER);
665 Если (bIsZeroScaled)
667   Записывает в bZeroScaled значение true
671 Если (bZeroScaled && !bIsZeroScaled)
673   Вызывает MarkAllMeshesDirty()
674   Записывает в bZeroScaled значение false
```

<a id="sym-846675"></a>

## UAvaShapeDynamicMeshBase::SetOverridePrimaryUVParams

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 678 · function

```
void UAvaShapeDynamicMeshBase::SetOverridePrimaryUVParams(int32 InMeshIndex,bool bInOverride)
```

AST · строки 678–688

```
680 Если (InMeshIndex != MESH_INDEX_PRIMARY)
682   Если (FAvaShapeMeshData* MeshData = GetMeshData(InMeshIndex))
684     Записывает в MeshData->bOverridePrimaryUVParams значение bInOverride
685     Вызывает OnUsesPrimaryUVParamsChanged(InMeshIndex)
```

<a id="sym-846676"></a>

## UAvaShapeDynamicMeshBase::GetOverridePrimaryUVParams

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 690 · function

```
bool UAvaShapeDynamicMeshBase::GetOverridePrimaryUVParams(int32 InMeshIndex) const
```

AST · строки 690–701

```
692 Если (InMeshIndex != MESH_INDEX_PRIMARY)
694   Если (const FAvaShapeMeshData* MeshData = GetMeshData(InMeshIndex))
696     Возвращает MeshData->bOverridePrimaryUVParams
700 Возвращает false
```

<a id="sym-846677"></a>

## UAvaShapeDynamicMeshBase::IsMeshSizeValid

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 703 · function

```
bool UAvaShapeDynamicMeshBase::IsMeshSizeValid() const
```

AST · строки 703–714

```
705 Если (const UDynamicMeshComponent* DynMeshComp = GetShapeMeshComponent())
707   Если (DynMeshComp->GetComponentScale().GetMin() <= UE_KINDA_SMALL_NUMBER)
709     Возвращает false
711   Возвращает true
713 Возвращает false
```

<a id="sym-846678"></a>

## UAvaShapeDynamicMeshBase::GenerateMesh

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 716 · function

```
bool UAvaShapeDynamicMeshBase::GenerateMesh()
```

AST · строки 716–769

```
718 Если (!bAllMeshDirty && !bAnyMeshDirty)
720   Возвращает false
723 Записывает в bAllMeshDirty значение false
724 Записывает в bAnyMeshDirty значение false
726 Если (!ClearMesh())
728   Возвращает false
731 Объявляет — const TSet<int32> Keys = GetMeshesIndexes();
733 Перебор — for (const int32 MeshIndex : Keys)
735   Объявляет — FAvaShapeMeshData* MeshData = GetMeshData(MeshIndex);
738   Записывает в MeshData->bMeshDirty значение IsMeshDirty(MeshIndex)
740   Если (!MeshData->bMeshDirty)
742     Переходит к следующей итерации — continue;
745   Записывает в MeshData->bMeshDirty значение false
748   Записывает в MeshData->bMeshVisible значение IsMeshVisible(MeshIndex)
750   Если (!MeshData->bMeshVisible)
752     Вызывает ClearDynamicMeshSection(MeshIndex)
753     Переходит к следующей итерации — continue;
757   Если (IsMeshSizeValid())
759     Записывает в MeshData->Mesh.bUpdateRequired значение CreateMesh(MeshData->Mesh)
761     Объявляет — FAvaShapeMaterialUVParameters& InUseParams = *GetInUseMaterialUVParams(MeshIndex);
762     Записывает в InUseParams.bUVsDirty значение true
766 Записывает в bVerticesDirty значение false
768 Возвращает true
```

<a id="sym-846679"></a>

## UAvaShapeDynamicMeshBase::GenerateUV

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 771 · function

```
bool UAvaShapeDynamicMeshBase::GenerateUV()
```

AST · строки 771–806

```
773 Объявляет — const TSet<int32> Keys = GetMeshesIndexes();
775 Объявляет — bool bUVUpdated = false;
776 Перебор — for (const int32 MeshIndex : Keys)
778   Объявляет — FAvaShapeMeshData* MeshData = GetMeshData(MeshIndex);
780   Если (!MeshData->bMeshVisible || MeshData->Mesh.Vertices.Num() == 0)
782     Переходит к следующей итерации — continue;
785   Если (!GetInUseMaterialUVParams(MeshIndex)->bUVsDirty)
787     Переходит к следующей итерации — continue;
790   Вызывает MeshData->Mesh.UVs.Empty()
791   Если (CreateUVs(MeshData->Mesh, *GetInUseMaterialUVParams(MeshIndex)))
793     Записывает в bUVUpdated значение true
794     Записывает в MeshData->Mesh.bUpdateRequired значение true
796     Если (MeshIndex != MESH_INDEX_PRIMARY)
798       Записывает в MeshData->MaterialUVParams.bUVsDirty значение false
803 Записывает в GetMaterialUVParamsPtr(MESH_INDEX_PRIMARY)->bUVsDirty значение false
805 Возвращает bUVUpdated
```

<a id="sym-846680"></a>

## UAvaShapeDynamicMeshBase::OnMeshUpdateFinished

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 808 · function

```
void UAvaShapeDynamicMeshBase::OnMeshUpdateFinished()
```

AST · строки 808–831

```
810 Если (UActorModifierCoreStack* ShapeModifierStack = UActorModifierCoreSubsystem::Get()->GetActorModifierStack(GetShapeActor()))
813   Объявляет — TWeakObjectPtr<UAvaShapeDynamicMeshBase> ThisWeak(this);
814   Объявляет — auto RestoreMeshFunction = [ThisWeak]() { UAvaShapeDynamicMeshBase* This = ThisWeak.Get(); if (!This) { return; } This->RestoreCachedMesh(/** Reset */false); };
826   Вызывает ShapeModifierStack->ProcessFunctionOnRestore(RestoreMeshFunction)
829   Вызывает ShapeModifierStack->MarkModifierDirty()
```

<a id="sym-846681"></a>

## UAvaShapeDynamicMeshBase::OnMeshUpdateFinished::__anone6a55e4b0602

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 815 · function

```
UAvaShapeDynamicMeshBase::OnMeshUpdateFinished::__anone6a55e4b0602()
```

Лямбда AST · строки 815–823

```
814 Захват лямбды — [ThisWeak]
816 Объявляет — UAvaShapeDynamicMeshBase* This = ThisWeak.Get();
817 Если (!This)
819   Завершает вызов без значения
822 Вызывает This->RestoreCachedMesh(/** Reset */false)
```

<a id="sym-846682"></a>

## UAvaShapeDynamicMeshBase::GetTicker

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 833 · function

```
FTSTicker & UAvaShapeDynamicMeshBase::GetTicker() const
```

Границы Ctags · строки 833–844

```
835 Если (const UWorld* const World = GetWorld())
837   Если (UAvaSceneSubsystem* const SceneSubsystem = World->GetSubsystem<UAvaSceneSubsystem>())
839     Возвращает SceneSubsystem->GetTicker()
842 Вызывает UE_LOGF(LogAvaDynamicMesh, Verbose, "No valid Motion Design Scene Subsystem was found to retrieve ticker. Defaulting to Core Ticker.")
843 Возвращает FTSTicker::GetCoreTicker()
```

<a id="sym-846683"></a>

## UAvaShapeDynamicMeshBase::GetMesh

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 846 · function

```
FAvaShapeMesh * UAvaShapeDynamicMeshBase::GetMesh(int32 MeshIndex)
```

AST · строки 846–854

```
848 Если (FAvaShapeMeshData* MeshData = GetMeshData(MeshIndex))
850   Возвращает &MeshData->Mesh
853 Возвращает nullptr
```

<a id="sym-846684"></a>

## UAvaShapeDynamicMeshBase::IsValidMeshIndex

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 856 · function

```
bool UAvaShapeDynamicMeshBase::IsValidMeshIndex(int32 InMeshIndex) const
```

Возвращает результат MeshDatas.Contains с аргументами InMeshIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 856–859

```
858 Возвращает MeshDatas.Contains(InMeshIndex)
```

<a id="sym-846685"></a>

## UAvaShapeDynamicMeshBase::SetMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 861 · function

```
void UAvaShapeDynamicMeshBase::SetMaterial(int32 InMeshIndex,UMaterialInterface * InNewMaterial)
```

AST · строки 861–877

```
863 Если (InMeshIndex == INDEX_NONE)
865   Вызывает SetUsePrimaryMaterialEverywhere(true)
866   Записывает в InMeshIndex значение MESH_INDEX_PRIMARY
868 Иначе
868   Если (InMeshIndex != MESH_INDEX_PRIMARY && GetUsePrimaryMaterialEverywhere())
870     Вызывает SetUsePrimaryMaterialEverywhere(false)
873 Если (SetMaterialDirect(InMeshIndex, InNewMaterial))
875   Вызывает OnMaterialChanged(InMeshIndex)
```

<a id="sym-846686"></a>

## UAvaShapeDynamicMeshBase::SetMaterialDirect

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 879 · function

```
bool UAvaShapeDynamicMeshBase::SetMaterialDirect(int32 MeshIndex,UMaterialInterface * NewMaterial)
```

AST · строки 879–889

```
881 Если (FAvaShapeMeshData* MeshData = GetMeshData(MeshIndex))
883   Записывает в MeshData->Material значение NewMaterial
884   Вызывает SetShapeComponentMaterial(MeshIndex, NewMaterial)
885   Возвращает true
888 Возвращает false
```

<a id="sym-846687"></a>

## UAvaShapeDynamicMeshBase::GetParametricMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 891 · function

```
const FAvaShapeParametricMaterial & UAvaShapeDynamicMeshBase::GetParametricMaterial(int32 InMeshIndex) const
```

Границы Ctags · строки 891–900

```
893 Если (const FAvaShapeMeshData* MeshData = GetMeshData(InMeshIndex))
895   Возвращает MeshData->ParametricMaterial
898 Объявляет — static const FAvaShapeParametricMaterial DefaultParametricMaterial;
899 Возвращает DefaultParametricMaterial
```

<a id="sym-846688"></a>

## UAvaShapeDynamicMeshBase::GetParametricMaterialPtr

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 902 · function

```
FAvaShapeParametricMaterial * UAvaShapeDynamicMeshBase::GetParametricMaterialPtr(int32 InMeshIndex)
```

AST · строки 902–910

```
904 Если (FAvaShapeMeshData* MeshData = GetMeshData(InMeshIndex))
906   Возвращает &MeshData->ParametricMaterial
909 Возвращает nullptr
```

<a id="sym-846689"></a>

## UAvaShapeDynamicMeshBase::SetParametricMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 912 · function

```
void UAvaShapeDynamicMeshBase::SetParametricMaterial(int32 InMeshIndex,const FAvaShapeParametricMaterial & InNewMaterialParams)
```

AST · строки 912–919

```
914 Если (FAvaShapeMeshData* MeshData = GetMeshData(InMeshIndex))
916   Записывает в MeshData->ParametricMaterial значение InNewMaterialParams
917   Вызывает OnParametricMaterialChanged(InMeshIndex)
```

<a id="sym-846690"></a>

## UAvaShapeDynamicMeshBase::GetMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 921 · function

```
UMaterialInterface * UAvaShapeDynamicMeshBase::GetMaterial(int32 InMeshIndex) const
```

AST · строки 921–929

```
923 Если (const FAvaShapeMeshData* MeshData = GetMeshData(InMeshIndex))
925   Возвращает MeshData->Material
928 Возвращает nullptr
```

<a id="sym-846691"></a>

## UAvaShapeDynamicMeshBase::GetInUseMaterialUVParams

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 931 · function

```
const FAvaShapeMaterialUVParameters * UAvaShapeDynamicMeshBase::GetInUseMaterialUVParams(int32 MeshIndex) const
```

AST · строки 931–944

```
933 Если (const FAvaShapeMeshData* MeshData = GetMeshData(MeshIndex))
935   Если (!MeshData->bOverridePrimaryUVParams)
937     Возвращает &GetMeshData(MESH_INDEX_PRIMARY)->MaterialUVParams
940   Возвращает &MeshData->MaterialUVParams
943 Возвращает nullptr
```

<a id="sym-846692"></a>

## UAvaShapeDynamicMeshBase::GetMaterialUVParams

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 946 · function

```
const FAvaShapeMaterialUVParameters & UAvaShapeDynamicMeshBase::GetMaterialUVParams(int32 MeshIndex) const
```

Границы Ctags · строки 946–955

```
948 Если (const FAvaShapeMeshData* MeshData = GetMeshData(MeshIndex))
950   Возвращает MeshData->MaterialUVParams
953 Объявляет — static const FAvaShapeMaterialUVParameters DefaultMaterialUVParams;
954 Возвращает DefaultMaterialUVParams
```

<a id="sym-846693"></a>

## UAvaShapeDynamicMeshBase::GetInUseMaterialUVParams

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 957 · function

```
FAvaShapeMaterialUVParameters * UAvaShapeDynamicMeshBase::GetInUseMaterialUVParams(int32 MeshIndex)
```

AST · строки 957–970

```
959 Если (FAvaShapeMeshData* MeshData = GetMeshData(MeshIndex))
961   Если (!MeshData->bOverridePrimaryUVParams)
963     Возвращает &GetMeshData(MESH_INDEX_PRIMARY)->MaterialUVParams
966   Возвращает &MeshData->MaterialUVParams
969 Возвращает nullptr
```

<a id="sym-846694"></a>

## UAvaShapeDynamicMeshBase::GetMaterialUVParamsPtr

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 972 · function

```
FAvaShapeMaterialUVParameters * UAvaShapeDynamicMeshBase::GetMaterialUVParamsPtr(int32 MeshIndex)
```

AST · строки 972–980

```
974 Если (FAvaShapeMeshData* MeshData = GetMeshData(MeshIndex))
976   Возвращает &MeshData->MaterialUVParams
979 Возвращает nullptr
```

<a id="sym-846695"></a>

## UAvaShapeDynamicMeshBase::SetMaterialUVParams

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 982 · function

```
void UAvaShapeDynamicMeshBase::SetMaterialUVParams(int32 InMeshIndex,const FAvaShapeMaterialUVParameters & InParams)
```

AST · строки 982–989

```
984 Если (FAvaShapeMeshData* MeshData = GetMeshData(InMeshIndex))
986   Записывает в MeshData->MaterialUVParams значение InParams
987   Вызывает OnUVParamsChanged(InMeshIndex)
```

<a id="sym-846696"></a>

## UAvaShapeDynamicMeshBase::GetMaterialUVMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 991 · function

```
EAvaShapeUVMode UAvaShapeDynamicMeshBase::GetMaterialUVMode(int32 MeshIndex) const
```

AST · строки 991–994

```
993 Возвращает GetMaterialUVParams(MeshIndex).Mode
```

<a id="sym-846697"></a>

## UAvaShapeDynamicMeshBase::SetMaterialUVMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 996 · function

```
bool UAvaShapeDynamicMeshBase::SetMaterialUVMode(int32 MeshIndex,EAvaShapeUVMode InUVMode)
```

AST · строки 996–1014

```
998 Объявляет — FAvaShapeMaterialUVParameters* Params = GetMaterialUVParamsPtr(MeshIndex);
1000 Если (Params == nullptr)
1002   Возвращает false
1005 Если (Params->Mode == InUVMode)
1007   Возвращает false
1010 Записывает в Params->Mode значение InUVMode
1011 Вызывает OnUVParamsChanged(MeshIndex)
1013 Возвращает true
```

<a id="sym-846698"></a>

## UAvaShapeDynamicMeshBase::GetMaterialUVAnchorPreset

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 1016 · function

```
EAvaAnchors UAvaShapeDynamicMeshBase::GetMaterialUVAnchorPreset(int32 MeshIndex) const
```

AST · строки 1016–1019

```
1018 Возвращает GetMaterialUVParams(MeshIndex).AnchorPreset
```

<a id="sym-846699"></a>

## UAvaShapeDynamicMeshBase::SetMaterialUVAnchorPreset

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 1021 · function

```
bool UAvaShapeDynamicMeshBase::SetMaterialUVAnchorPreset(int32 MeshIndex,EAvaAnchors InUVAnchorPreset)
```

AST · строки 1021–1040

```
1024 Объявляет — FAvaShapeMaterialUVParameters* Params = GetMaterialUVParamsPtr(MeshIndex);
1026 Если (Params == nullptr)
1028   Возвращает false
1031 Если (Params->AnchorPreset == InUVAnchorPreset)
1033   Возвращает false
1036 Записывает в Params->AnchorPreset значение InUVAnchorPreset
1037 Вызывает OnUVParamsChanged(MeshIndex)
1039 Возвращает true
```

<a id="sym-846700"></a>

## UAvaShapeDynamicMeshBase::GetMaterialUVRotation

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 1042 · function

```
float UAvaShapeDynamicMeshBase::GetMaterialUVRotation(int32 MeshIndex) const
```

AST · строки 1042–1045

```
1044 Возвращает GetMaterialUVParams(MeshIndex).Rotation
```

<a id="sym-846701"></a>

## UAvaShapeDynamicMeshBase::SetMaterialUVRotation

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 1047 · function

```
bool UAvaShapeDynamicMeshBase::SetMaterialUVRotation(int32 MeshIndex,float InUVRotation)
```

AST · строки 1047–1070

```
1049 Объявляет — FAvaShapeMaterialUVParameters* Params = GetMaterialUVParamsPtr(MeshIndex);
1051 Если (Params == nullptr)
1053   Возвращает false
1056 Если (Params->Rotation == InUVRotation)
1058   Возвращает false
1061 Если (InUVRotation < -360.f || InUVRotation > 360.f)
1063   Возвращает false
1066 Записывает в Params->Rotation значение InUVRotation
1067 Вызывает OnUVParamsChanged(MeshIndex)
1069 Возвращает true
```

<a id="sym-846702"></a>

## UAvaShapeDynamicMeshBase::GetMaterialUVAnchor

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 1072 · function

```
const FVector2D & UAvaShapeDynamicMeshBase::GetMaterialUVAnchor(int32 MeshIndex) const
```

Границы Ctags · строки 1072–1075

```
1074 Возвращает GetMaterialUVParams(MeshIndex).Anchor
```

<a id="sym-846703"></a>

## UAvaShapeDynamicMeshBase::SetMaterialUVAnchor

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 1077 · function

```
bool UAvaShapeDynamicMeshBase::SetMaterialUVAnchor(int32 MeshIndex,const FVector2D & InUVAnchor)
```

AST · строки 1077–1095

```
1079 Объявляет — FAvaShapeMaterialUVParameters* Params = GetMaterialUVParamsPtr(MeshIndex);
1081 Если (Params == nullptr)
1083   Возвращает false
1086 Если (Params->Anchor == InUVAnchor)
1088   Возвращает false
1091 Записывает в Params->Anchor значение InUVAnchor
1092 Вызывает OnUVParamsChanged(MeshIndex)
1094 Возвращает true
```

<a id="sym-846704"></a>

## UAvaShapeDynamicMeshBase::GetMaterialUVScale

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 1097 · function

```
const FVector2D & UAvaShapeDynamicMeshBase::GetMaterialUVScale(int32 MeshIndex) const
```

Границы Ctags · строки 1097–1100

```
1099 Возвращает GetMaterialUVParams(MeshIndex).Scale
```

<a id="sym-846705"></a>

## UAvaShapeDynamicMeshBase::SetMaterialUVScale

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 1102 · function

```
bool UAvaShapeDynamicMeshBase::SetMaterialUVScale(int32 MeshIndex,const FVector2D & InUVScale)
```

AST · строки 1102–1125

```
1104 Объявляет — FAvaShapeMaterialUVParameters* Params = GetMaterialUVParamsPtr(MeshIndex);
1106 Если (Params == nullptr)
1108   Возвращает false
1111 Если (Params->Scale == InUVScale)
1113   Возвращает false
1116 Если (InUVScale.X <= 0.f || InUVScale.Y <= 0.f)
1118   Возвращает false
1121 Записывает в Params->Scale значение InUVScale
1122 Вызывает OnUVParamsChanged(MeshIndex)
1124 Возвращает true
```

<a id="sym-846706"></a>

## UAvaShapeDynamicMeshBase::GetMaterialUVOffset

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 1127 · function

```
const FVector2D & UAvaShapeDynamicMeshBase::GetMaterialUVOffset(int32 MeshIndex) const
```

Границы Ctags · строки 1127–1130

```
1129 Возвращает GetMaterialUVParams(MeshIndex).Offset
```

<a id="sym-846707"></a>

## UAvaShapeDynamicMeshBase::SetMaterialUVOffset

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 1132 · function

```
bool UAvaShapeDynamicMeshBase::SetMaterialUVOffset(int32 MeshIndex,const FVector2D & InUVOffset)
```

AST · строки 1132–1150

```
1134 Объявляет — FAvaShapeMaterialUVParameters* Params = GetMaterialUVParamsPtr(MeshIndex);
1136 Если (Params == nullptr)
1138   Возвращает false
1141 Если (Params->Offset == InUVOffset)
1143   Возвращает false
1146 Записывает в Params->Offset значение InUVOffset
1147 Вызывает OnUVParamsChanged(MeshIndex)
1149 Возвращает true
```

<a id="sym-846708"></a>

## UAvaShapeDynamicMeshBase::GetMaterialHorizontalFlip

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 1152 · function

```
bool UAvaShapeDynamicMeshBase::GetMaterialHorizontalFlip(int32 MeshIndex) const
```

AST · строки 1152–1155

```
1154 Возвращает GetMaterialUVParams(MeshIndex).bFlipHorizontal
```

<a id="sym-846709"></a>

## UAvaShapeDynamicMeshBase::SetMaterialHorizontalFlip

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 1157 · function

```
bool UAvaShapeDynamicMeshBase::SetMaterialHorizontalFlip(int32 MeshIndex,bool InHorizontalFlip)
```

AST · строки 1157–1175

```
1159 Объявляет — FAvaShapeMaterialUVParameters* Params = GetMaterialUVParamsPtr(MeshIndex);
1161 Если (Params == nullptr)
1163   Возвращает false
1166 Если (Params->bFlipHorizontal == InHorizontalFlip)
1168   Возвращает false
1171 Записывает в Params->bFlipHorizontal значение InHorizontalFlip
1172 Вызывает OnUVParamsChanged(MeshIndex)
1174 Возвращает true
```

<a id="sym-846710"></a>

## UAvaShapeDynamicMeshBase::GetMaterialVerticalFlip

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 1177 · function

```
bool UAvaShapeDynamicMeshBase::GetMaterialVerticalFlip(int32 MeshIndex) const
```

AST · строки 1177–1180

```
1179 Возвращает GetMaterialUVParams(MeshIndex).bFlipVertical
```

<a id="sym-846711"></a>

## UAvaShapeDynamicMeshBase::SetMaterialVerticalFlip

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 1182 · function

```
bool UAvaShapeDynamicMeshBase::SetMaterialVerticalFlip(int32 MeshIndex,bool InVerticalFlip)
```

AST · строки 1182–1200

```
1184 Объявляет — FAvaShapeMaterialUVParameters* Params = GetMaterialUVParamsPtr(MeshIndex);
1186 Если (Params == nullptr)
1188   Возвращает false
1191 Если (Params->bFlipVertical == InVerticalFlip)
1193   Возвращает false
1196 Записывает в Params->bFlipVertical значение InVerticalFlip
1197 Вызывает OnUVParamsChanged(MeshIndex)
1199 Возвращает true
```

<a id="sym-846712"></a>

## UAvaShapeDynamicMeshBase::GenerateTangents

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 1202 · function

```
bool UAvaShapeDynamicMeshBase::GenerateTangents()
```

AST · строки 1202–1240

```
1204 Объявляет — UDynamicMeshComponent* DynMeshComp = GetShapeMeshComponent();
1206 Если (!DynMeshComp)
1208   Возвращает false
1212 Вызывает UE::Private::AvaShape::EditMesh(this, [this](FDynamicMesh3& EditMesh) { constexpr int32 UVLayer = 0; if (!EditMesh.HasAttributes() || EditMesh.Attributes()->NumUVLayers() <= UVLayer || EditMesh.Attributes()->NumNormalLayers() == 0) { return; } if (EditMesh.Attributes()->HasTangentSpace() == false) { EditMesh.Attributes()->EnableTangents(); } FComputeTangentsOptions TangentOptions; TangentOptions.bAveraged = true; TangentOptions.bParallel = !MeshUpdateContext.IsSet() || !MeshUpdateContext->bParallel; // do not do parallel operation if already parallel. FMeshTangentsd Tangents(&EditMesh); Tangents.ComputeTriVertexTangents( EditMesh.Attributes()->PrimaryNormals(), EditMesh.Attributes()->GetUVLayer(UVLayer), TangentOptions); Tangents.CopyToOverlays(EditMesh); } , EDynamicMeshChangeType::GeneralEdit , EDynamicMeshAttributeChangeFlags::Unknown)
1239 Возвращает true
```

<a id="sym-846713"></a>

## UAvaShapeDynamicMeshBase::GenerateTangents::__anone6a55e4b0702

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 1214 · function

```
UAvaShapeDynamicMeshBase::GenerateTangents::__anone6a55e4b0702(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 1214–1235

```
1213 Захват лямбды — [this]
1215 Объявляет — constexpr int32 UVLayer = 0;
1216 Если (!EditMesh.HasAttributes() || EditMesh.Attributes()->NumUVLayers() <= UVLayer || EditMesh.Attributes()->NumNormalLayers() == 0)
1218   Завершает вызов без значения
1220 Если (EditMesh.Attributes()->HasTangentSpace() == false)
1222   Вызывает EditMesh.Attributes()->EnableTangents()
1225 Объявляет — FComputeTangentsOptions TangentOptions;
1226 Записывает в TangentOptions.bAveraged значение true
1227 Записывает в TangentOptions.bParallel значение !MeshUpdateContext.IsSet() || !MeshUpdateContext->bParallel
1229 Объявляет — FMeshTangentsd Tangents(&EditMesh);
1230 Вызывает Tangents.ComputeTriVertexTangents( EditMesh.Attributes()->PrimaryNormals(), EditMesh.Attributes()->GetUVLayer(UVLayer), TangentOptions)
1234 Вызывает Tangents.CopyToOverlays(EditMesh)
```

<a id="sym-846714"></a>

## UAvaShapeDynamicMeshBase::GenerateNormals

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 1242 · function

```
bool UAvaShapeDynamicMeshBase::GenerateNormals()
```

AST · строки 1242–1256

```
1244 Объявляет — UDynamicMeshComponent* DynMeshComp = GetShapeMeshComponent();
1246 Если (!DynMeshComp)
1248   Возвращает false
1251 Объявляет — const FGeometryScriptCalculateNormalsOptions NormalOptions;
1253 Вызывает UGeometryScriptLibrary_MeshNormalsFunctions::RecomputeNormals(DynMeshComp->GetDynamicMesh(), NormalOptions)
1255 Возвращает true
```

<a id="sym-846715"></a>

## UAvaShapeDynamicMeshBase::OnUVParamsChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 1258 · function

```
void UAvaShapeDynamicMeshBase::OnUVParamsChanged(int32 MeshIndex)
```

AST · строки 1258–1265

```
1260 Если (FAvaShapeMaterialUVParameters* UVParams = GetMaterialUVParamsPtr(MeshIndex))
1262   Записывает в UVParams->bUVsDirty значение true
1263   Вызывает RequestUpdate()
```

<a id="sym-846716"></a>

## UAvaShapeDynamicMeshBase::OnUsesPrimaryUVParamsChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 1267 · function

```
void UAvaShapeDynamicMeshBase::OnUsesPrimaryUVParamsChanged(int32 MeshIndex)
```

AST · строки 1267–1288

```
1269 Объявляет — FAvaShapeMeshData* PrimaryMeshData = GetMeshData(MESH_INDEX_PRIMARY);
1270 Объявляет — FAvaShapeMeshData* MeshData = GetMeshData(MeshIndex);
1272 Если (PrimaryMeshData && MeshData)
1274   Если ((MeshData->ParametricMaterial.IsParametricMaterial(MeshData->Material)) && MeshData->bOverridePrimaryUVParams)
1276     Записывает в MeshData->MaterialType значение EMaterialType::Parametric
1279   Если (!MeshData->bOverridePrimaryUVParams)
1281     Записывает в PrimaryMeshData->MaterialUVParams.bUVsDirty значение true
1283   Иначе
1285     Записывает в MeshData->MaterialUVParams.bUVsDirty значение true
```

<a id="sym-846717"></a>

## UAvaShapeDynamicMeshBase::OnMeshChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 1290 · function

```
void UAvaShapeDynamicMeshBase::OnMeshChanged(int32 MeshIndex)
```

Передаёт управление MarkAllMeshesDirty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1290–1293

```
1292 Вызывает MarkAllMeshesDirty()
```

<a id="sym-846718"></a>

## UAvaShapeDynamicMeshBase::OnMaterialChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 1295 · function

```
void UAvaShapeDynamicMeshBase::OnMaterialChanged(int32 MaterialIndex)
```

AST · строки 1295–1342

```
1297 Если (!IsValidMeshIndex(MaterialIndex))
1299   Завершает вызов без значения
1302 Объявляет — FAvaShapeMeshData* MeshSection = GetMeshData(MaterialIndex);
1303 Объявляет — UMaterialInterface* Material = MeshSection->Material;
1306 Если (Material == nullptr)
1308   Записывает в Material значение MeshSection->ParametricMaterial.GetOrCreateMaterial(GetShapeActor())
1309   Вызывает SetMaterialDirect(MaterialIndex, Material)
1312 Если (MeshSection->ParametricMaterial.IsParametricMaterial(Material))
1314   Записывает в MeshSection->MaterialType значение EMaterialType::Parametric
1316 Иначе
1316   Если (Cast<UDynamicMaterialInstance>(Material) != nullptr)
1318     Записывает в MeshSection->MaterialType значение EMaterialType::MaterialDesigner
1320   Иначе
1322     Записывает в MeshSection->MaterialType значение EMaterialType::Asset
1325 Вызывает SetShapeComponentMaterial(MaterialIndex, Material)
1327 Записывает в GetInUseMaterialUVParams(MaterialIndex)->bUVsDirty значение true
1329 Если (bUsePrimaryMaterialEverywhere)
1332   Если (MaterialIndex == MESH_INDEX_PRIMARY)
1334     Вызывает OnUsePrimaryMaterialEverywhereChanged()
1337   Иначе
1337     Если (Material != GetMaterial(MESH_INDEX_PRIMARY))
1339       Записывает в bUsePrimaryMaterialEverywhere значение false
```

<a id="sym-846719"></a>

## UAvaShapeDynamicMeshBase::OnMaterialTypeChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 1344 · function

```
void UAvaShapeDynamicMeshBase::OnMaterialTypeChanged(int32 MaterialIndex)
```

AST · строки 1344–1410

```
1346 Если (const FAvaShapeMeshData* MeshData = GetMeshData(MaterialIndex))
1348   Выбор ветви — switch (MeshData->MaterialType)
1350     Ветка (EMaterialType::Asset)
1352       Объявляет — UMaterialInterface* CurrentMaterial = GetMaterial(MaterialIndex);
1354       Если (!IsValid(CurrentMaterial) || CurrentMaterial->IsA<UDynamicMaterialInstance>())
1356         Записывает в CurrentMaterial значение nullptr
1359       Если (!bUsePrimaryMaterialEverywhere)
1361         Вызывает SetMaterialDirect(MaterialIndex, CurrentMaterial)
1363       Иначе
1365         Перебор — for (const int32 SectionIndex : GetMeshesIndexes())
1367           Вызывает SetMaterialDirect(SectionIndex, CurrentMaterial)
1371       Выходит из ближайшего цикла или switch — break;
1374     Ветка (EMaterialType::Parametric)
1375       Вызывает SetMaterial(MaterialIndex, nullptr)
1376       Выходит из ближайшего цикла или switch — break;
1378     Ветка (EMaterialType::MaterialDesigner)
1380       Если (Cast<UDynamicMaterialInstance>(GetMaterial(MaterialIndex)) == nullptr)
1382         Ветка препроцессора — #if WITH_EDITOR
1383           Объявляет — UDynamicMaterialInstanceFactory* DynamicMaterialInstanceFactory = NewObject<UDynamicMaterialInstanceFactory>();
1384           Вызывает check(DynamicMaterialInstanceFactory)
1386           Объявляет — UDynamicMaterialInstance* NewInstance = Cast<UDynamicMaterialInstance>(DynamicMaterialInstanceFactory->FactoryCreateNew( UDynamicMaterialInstance::StaticClass(), this, NAME_None, RF_Transactional, nullptr, GWarn ));
1394           Ветка препроцессора — #else
1395             Объявляет — UDynamicMaterialInstance* NewInstance = NewObject<UDynamicMaterialInstance>(this);
1397         Вызывает SetMaterial(MaterialIndex, NewInstance)
1399         Ветка препроцессора — #if WITH_EDITOR
1400           Объявляет — const FDMObjectMaterialProperty ObjectMaterialProperty = FDMObjectMaterialProperty(GetShapeMeshComponent(), MaterialIndex);
1402           Объявляет — const IDynamicMaterialEditorModule& MaterialDesignerModule = IDynamicMaterialEditorModule::Get();
1403           Вызывает MaterialDesignerModule.OpenMaterialObjectProperty(ObjectMaterialProperty, GetWorld(), /* Invoke Tab */ true)
1406       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-846720"></a>

## UAvaShapeDynamicMeshBase::OnParametricMaterialChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 1412 · function

```
void UAvaShapeDynamicMeshBase::OnParametricMaterialChanged(int32 MaterialIndex)
```

AST · строки 1412–1460

```
1414 Если (!IsValidMeshIndex(MaterialIndex))
1416   Завершает вызов без значения
1419 Объявляет — FAvaShapeParametricMaterial* ParametricMaterial = GetParametricMaterialPtr(MaterialIndex);
1421 Объявляет — UMaterialInterface* ParametricMaterialInstance = ParametricMaterial->GetOrCreateMaterial(GetShapeActor());
1423 Объявляет — UMaterialInterface* CurrentMaterial = GetMaterial(MaterialIndex);
1426 Если (ParametricMaterial->IsParametricMaterial(CurrentMaterial) && CurrentMaterial != ParametricMaterialInstance)
1428   Вызывает SetMaterial(MaterialIndex, ParametricMaterialInstance)
1432 Если (IsMaterialType(MaterialIndex, EMaterialType::Parametric) && CurrentMaterial != ParametricMaterialInstance)
1434   Вызывает SetMaterial(MaterialIndex, ParametricMaterialInstance)
1437 Если (MaterialIndex == MESH_INDEX_PRIMARY)
1439   Объявляет — FAvaShapeMeshData* MeshData = GetMeshData(MESH_INDEX_PRIMARY);
1441   Если (MeshData->ParametricMaterial.IsParametricMaterial(GetMaterial(MESH_INDEX_PRIMARY)))
1443     Записывает в MeshData->MaterialType значение EMaterialType::Parametric
1446   Если (bUsePrimaryMaterialEverywhere)
1448     Вызывает OnUsePrimaryMaterialEverywhereChanged()
1451 Иначе
1453   Объявляет — FAvaShapeMeshData* MeshData = GetMeshData(MaterialIndex);
1455   Если (MeshData->ParametricMaterial.IsParametricMaterial(GetMaterial(MaterialIndex)))
1457     Записывает в MeshData->MaterialType значение EMaterialType::Parametric
```

<a id="sym-846721"></a>

## UAvaShapeDynamicMeshBase::ClearMesh

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 1462 · function

```
bool UAvaShapeDynamicMeshBase::ClearMesh()
```

AST · строки 1462–1476

```
1464 Объявляет — const TSet<int32> Keys = GetMeshesIndexes();
1466 Перебор — for (const int32 MeshIndex : Keys)
1468   Если (FAvaShapeMeshData* MeshData = GetMeshData(MeshIndex); MeshData->bMeshDirty)
1471     Вызывает MeshData->Mesh.Clear()
1475 Возвращает true
```

<a id="sym-846722"></a>

## UAvaShapeDynamicMeshBase::IsDynamicMeshInitialized

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 1478 · function

```
bool UAvaShapeDynamicMeshBase::IsDynamicMeshInitialized() const
```

AST · строки 1478–1492

```
1480 Объявляет — bool bHasMeshData = false;
1481 Если (UDynamicMeshComponent* DynMeshComp = GetShapeMeshComponent())
1483   Вызывает DynMeshComp->GetDynamicMesh()->ProcessMesh([&bHasMeshData](const FDynamicMesh3& InMesh) { bHasMeshData = InMesh.HasAttributes() && InMesh.Attributes()->NumNormalLayers() > 0 && InMesh.Attributes()->NumPolygroupLayers() > 0 && InMesh.Attributes()->NumUVLayers() > 0; })
1491 Возвращает bHasMeshData
```

<a id="sym-846723"></a>

## UAvaShapeDynamicMeshBase::IsDynamicMeshInitialized::__anone6a55e4b0802

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 1484 · function

```
UAvaShapeDynamicMeshBase::IsDynamicMeshInitialized::__anone6a55e4b0802(const FDynamicMesh3& InMesh)
```

Лямбда AST · строки 1484–1489

```
1483 Захват лямбды — [&bHasMeshData]
1485 Записывает в bHasMeshData значение InMesh.HasAttributes() && InMesh.Attributes()->NumNormalLayers() > 0 && InMesh.Attributes()->NumPolygroupLayers() > 0 && InMesh.Attributes()->NumUVLayers() > 0
```

<a id="sym-846724"></a>

## UAvaShapeDynamicMeshBase::UpdateVertices

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 1494 · function

```
void UAvaShapeDynamicMeshBase::UpdateVertices()
```

AST · строки 1494–1510

```
1496 Если (!bVerticesDirty)
1498   Завершает вызов без значения
1501 Записывает в bVerticesDirty значение false
1503 Объявляет — const TSet<int32> Keys = GetMeshesIndexes();
1505 Перебор — for (const int32 MeshIndex : Keys)
1507   Объявляет — FAvaShapeMeshData* MeshData = GetMeshData(MeshIndex);
1508   Записывает в MeshData->Mesh.bUpdateRequired значение true
```

<a id="sym-846725"></a>

## UAvaShapeDynamicMeshBase::OnMeshSectionUpdated

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 1512 · function

```
bool UAvaShapeDynamicMeshBase::OnMeshSectionUpdated(FAvaShapeMesh & InMesh)
```

AST · строки 1512–1527

```
1514 Если (InMesh.Vertices.Num() == 0)
1516   Вызывает ClearDynamicMeshSection(InMesh.GetMeshIndex())
1517   Возвращает true
1520 Если (!MeshUpdateContext.IsSet())
1522   Записывает в InMesh.bUpdateRequired значение true
1523   Возвращает true
1526 Возвращает UpdateDynamicMesh(InMesh)
```

<a id="sym-846726"></a>

## UAvaShapeDynamicMeshBase::GetAnchorFromNumerics

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 1529 · function

```
EAvaAnchors UAvaShapeDynamicMeshBase::GetAnchorFromNumerics(const FVector2D & AnchorNumeric)
```

AST · строки 1529–1577

```
1531 Если (AnchorNumeric.X == 0.f && AnchorNumeric.Y == 0.f)
1533   Возвращает EAvaAnchors::TopLeft
1536 Если (AnchorNumeric.X == 0.5f && AnchorNumeric.Y == 0.f)
1538   Возвращает EAvaAnchors::Top
1541 Если (AnchorNumeric.X == 1.f && AnchorNumeric.Y == 0.f)
1543   Возвращает EAvaAnchors::TopRight
1546 Если (AnchorNumeric.X == 0.0f && AnchorNumeric.Y == 0.5f)
1548   Возвращает EAvaAnchors::Left
1551 Если (AnchorNumeric.X == 0.5f && AnchorNumeric.Y == 0.5f)
1553   Возвращает EAvaAnchors::Center
1556 Если (AnchorNumeric.X == 1.f && AnchorNumeric.Y == 0.5f)
1558   Возвращает EAvaAnchors::Right
1561 Если (AnchorNumeric.X == 0.f && AnchorNumeric.Y == 1.f)
1563   Возвращает EAvaAnchors::BottomLeft
1566 Если (AnchorNumeric.X == 0.5f && AnchorNumeric.Y == 1.f)
1568   Возвращает EAvaAnchors::Bottom
1571 Если (AnchorNumeric.X == 1.f && AnchorNumeric.Y == 1.f)
1573   Возвращает EAvaAnchors::BottomRight
1576 Возвращает EAvaAnchors::Custom
```

<a id="sym-846727"></a>

## UAvaShapeDynamicMeshBase::GetNumericsFromAnchor

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 1579 · function

```
FVector2D UAvaShapeDynamicMeshBase::GetNumericsFromAnchor(EAvaAnchors AnchorEnum)
```

AST · строки 1579–1620

```
1581 Объявляет — FVector2D Anchor = FVector2D::ZeroVector;
1583 Выбор ветви — switch (ToUnderlyingType<EAvaAnchors>(AnchorEnum) & UE::Ava::AnchorPoints::Horizontal)
1585   Ветка default
1588   Ветка UE::Ava::AnchorPoints::Left
1590     Выходит из ближайшего цикла или switch — break;
1592   Ветка UE::Ava::AnchorPoints::HMiddle
1593     Записывает в Anchor.X значение 0.5f
1594     Выходит из ближайшего цикла или switch — break;
1596   Ветка UE::Ava::AnchorPoints::Right
1597     Записывает в Anchor.X значение 1.f
1598     Выходит из ближайшего цикла или switch — break;
1601 Выбор ветви — switch (ToUnderlyingType<EAvaAnchors>(AnchorEnum) & UE::Ava::AnchorPoints::Vertical)
1603   Ветка default
1606   Ветка UE::Ava::AnchorPoints::Top
1608     Выходит из ближайшего цикла или switch — break;
1610   Ветка UE::Ava::AnchorPoints::VMiddle
1611     Записывает в Anchor.Y значение 0.5f
1612     Выходит из ближайшего цикла или switch — break;
1614   Ветка UE::Ava::AnchorPoints::Bottom
1615     Записывает в Anchor.Y значение 1.f
1616     Выходит из ближайшего цикла или switch — break;
1619 Возвращает Anchor
```

<a id="sym-846728"></a>

## UAvaShapeDynamicMeshBase::HasSameTopology

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 1622 · function

```
bool UAvaShapeDynamicMeshBase::HasSameTopology(FAvaShapeMesh & InMesh)
```

AST · строки 1622–1634

```
1624 Объявляет — UDynamicMeshComponent* ProcMesh = GetShapeMeshComponent();
1626 Если (!ProcMesh)
1628   Возвращает false
1631 Возвращает !(InMesh.GetMeshIndex() >= ProcMesh->GetMesh()->MaxGroupID() || InMesh.Vertices.Num() != InMesh.VerticeIds.Num() || (InMesh.Triangles.Num() / 3) != InMesh.TriangleIds.Num())
```

<a id="sym-846729"></a>

## UAvaShapeDynamicMeshBase::CreateDynamicMesh

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 1636 · function

```
bool UAvaShapeDynamicMeshBase::CreateDynamicMesh(FAvaShapeMesh & InMesh)
```

AST · строки 1636–1728

```
1638 Объявляет — UDynamicMeshComponent* ProcMesh = GetShapeMeshComponent();
1640 Если (!ProcMesh)
1642   Возвращает false
1646 Если (InMesh.VerticeIds.Num() != 0 || InMesh.TriangleIds.Num() != 0)
1648   Вызывает UE_LOGF(LogAvaDynamicMesh, Warning, "CreateDynamicMesh %ls %i : VerticeIds %i, TriangleIds %i should be empty to create mesh", *GetMeshName(), InMesh.GetMeshIndex(), InMesh.VerticeIds.Num(), InMesh.TriangleIds.Num())
1649   Возвращает false
1653 Если (!(InMesh.Vertices.Num() == InMesh.Normals.Num()))
1655   Вызывает UE_LOGF(LogAvaDynamicMesh, Warning, "CreateDynamicMesh %ls %i : Arrays Vertices %i, Normals %i should have same length, invalid array given", *GetMeshName(), InMesh.GetMeshIndex(), InMesh.Vertices.Num(), InMesh.Normals.Num())
1656   Возвращает false
1660 Если ((InMesh.Triangles.Num() % 3) != 0)
1662   Вызывает UE_LOGF(LogAvaDynamicMesh, Warning, "CreateDynamicMesh %ls %i : Triangles array should be multiple of 3, %i invalid array given", *GetMeshName(), InMesh.GetMeshIndex(), InMesh.Triangles.Num())
1663   Возвращает false
1666 Записывает в InMesh.bUpdateRequired значение false
1668 Вызывает UE::Private::AvaShape::EditMesh(this, [this, &InMesh](FDynamicMesh3& Mesh) { // clear ids before adding them InMesh.ClearIds(); FDynamicMeshNormalOverlay* const NormalOverlay = Mesh.Attributes()->PrimaryNormals(); FDynamicMeshMaterialAttribute* const MaterialAttr = Mesh.Attributes()->GetMaterialID(); FDynamicMeshPolygroupAttribute* const PolyGroupAttr = Mesh.Attributes()->GetPolygroupLayer(InMesh.GetMeshIndex()); // process vertices infos for (int32 v = 0; v < InMesh.Vertices.Num(); v++) { int32 VId = Mesh.AppendVertex(InMesh.Vertices[v]); InMesh.VerticeIds.Add(VId); FVector3f Normal = static_cast<FVector3f>(InMesh.Normals[v]); int32 NId = NormalOverlay->AppendElement(Normal); InMesh.NormalIds.Add(NId); } // process triangles for (int32 t = 0; t < InMesh.Triangles.Num(); t += 3) { int32 Idx1 = InMesh.Triangles[t]; int32 Idx2 = InMesh.Triangles[t + 1]; int32 Idx3 = InMesh.Triangles[t + 2]; if (!InMesh.VerticeIds.IsValidIndex(Idx1) || !InMesh.VerticeIds.IsValidIndex(Idx2) || !InMesh.VerticeIds.IsValidIndex(Idx3)) { UE_LOGF(LogAvaDynamicMesh, Warning, "CreateDynamicMesh %ls %i : Invalid Vertice idx for triangle %i %i %i", *GetMeshName(), InMesh.GetMeshIndex(), Idx1, Idx2, Idx3); continue; } // get vertice id from DM int32 VId1 = InMesh.VerticeIds[Idx1]; int32 VId2 = InMesh.VerticeIds[Idx2]; int32 VId3 = InMesh.VerticeIds[Idx3]; // create triangle from vertices id int32 TId = Mesh.AppendTriangle(VId1, VId2, VId3, InMesh.GetMeshIndex()); if (TId < 0) { UE_LOGF(LogAvaDynamicMesh, Warning, "CreateDynamicMesh %ls %i : Invalid Triangle ID for mesh", *GetMeshName(), InMesh.GetMeshIndex()); continue; } InMesh.TriangleIds.Add(TId); // material MaterialAttr->SetValue(TId, InMesh.GetMeshIndex()); // poly group PolyGroupAttr->SetValue(TId, InMesh.GetMeshIndex()); // normals const FIndex3i NormalIds(InMesh.NormalIds[Idx1], InMesh.NormalIds[Idx2], InMesh.NormalIds[Idx3]); NormalOverlay->SetTriangle(TId, NormalIds, true); } } , EDynamicMeshChangeType::GeneralEdit , EDynamicMeshAttributeChangeFlags::MeshTopology)
1727 Возвращает true
```

<a id="sym-846730"></a>

## UAvaShapeDynamicMeshBase::CreateDynamicMesh::__anone6a55e4b0902

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 1670 · function

```
UAvaShapeDynamicMeshBase::CreateDynamicMesh::__anone6a55e4b0902(FDynamicMesh3& Mesh)
```

Лямбда AST · строки 1670–1724

```
1669 Захват лямбды — [this, &InMesh]
1672 Вызывает InMesh.ClearIds()
1674 Объявляет — FDynamicMeshNormalOverlay* const NormalOverlay = Mesh.Attributes()->PrimaryNormals();
1675 Объявляет — FDynamicMeshMaterialAttribute* const MaterialAttr = Mesh.Attributes()->GetMaterialID();
1676 Объявляет — FDynamicMeshPolygroupAttribute* const PolyGroupAttr = Mesh.Attributes()->GetPolygroupLayer(InMesh.GetMeshIndex());
1679 Цикл — for (int32 v = 0; v < InMesh.Vertices.Num(); v++)
1681   Объявляет — int32 VId = Mesh.AppendVertex(InMesh.Vertices[v]);
1682   Вызывает InMesh.VerticeIds.Add(VId)
1684   Объявляет — FVector3f Normal = static_cast<FVector3f>(InMesh.Normals[v]);
1685   Объявляет — int32 NId = NormalOverlay->AppendElement(Normal);
1686   Вызывает InMesh.NormalIds.Add(NId)
1690 Цикл — for (int32 t = 0; t < InMesh.Triangles.Num(); t += 3)
1692   Объявляет — int32 Idx1 = InMesh.Triangles[t];
1693   Объявляет — int32 Idx2 = InMesh.Triangles[t + 1];
1694   Объявляет — int32 Idx3 = InMesh.Triangles[t + 2];
1696   Если (!InMesh.VerticeIds.IsValidIndex(Idx1) || !InMesh.VerticeIds.IsValidIndex(Idx2) || !InMesh.VerticeIds.IsValidIndex(Idx3))
1700     Вызывает UE_LOGF(LogAvaDynamicMesh, Warning, "CreateDynamicMesh %ls %i : Invalid Vertice idx for triangle %i %i %i", *GetMeshName(), InMesh.GetMeshIndex(), Idx1, Idx2, Idx3)
1701     Переходит к следующей итерации — continue;
1705   Объявляет — int32 VId1 = InMesh.VerticeIds[Idx1];
1706   Объявляет — int32 VId2 = InMesh.VerticeIds[Idx2];
1707   Объявляет — int32 VId3 = InMesh.VerticeIds[Idx3];
1709   Объявляет — int32 TId = Mesh.AppendTriangle(VId1, VId2, VId3, InMesh.GetMeshIndex());
1710   Если (TId < 0)
1712     Вызывает UE_LOGF(LogAvaDynamicMesh, Warning, "CreateDynamicMesh %ls %i : Invalid Triangle ID for mesh", *GetMeshName(), InMesh.GetMeshIndex())
1713     Переходит к следующей итерации — continue;
1715   Вызывает InMesh.TriangleIds.Add(TId)
1717   Вызывает MaterialAttr->SetValue(TId, InMesh.GetMeshIndex())
1719   Вызывает PolyGroupAttr->SetValue(TId, InMesh.GetMeshIndex())
1721   Объявляет — const FIndex3i NormalIds(InMesh.NormalIds[Idx1], InMesh.NormalIds[Idx2], InMesh.NormalIds[Idx3]);
1722   Вызывает NormalOverlay->SetTriangle(TId, NormalIds, true)
```

<a id="sym-846731"></a>

## UAvaShapeDynamicMeshBase::UpdateDynamicMesh

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 1730 · function

```
bool UAvaShapeDynamicMeshBase::UpdateDynamicMesh(FAvaShapeMesh & InMesh)
```

AST · строки 1730–1787

```
1732 Объявляет — UDynamicMeshComponent* ProcMesh = GetShapeMeshComponent();
1734 Если (!ProcMesh)
1736   Возвращает false
1740 Если (InMesh.GetMeshIndex() >= ProcMesh->GetMesh()->MaxGroupID() || InMesh.Vertices.Num() != InMesh.VerticeIds.Num())
1743   Возвращает ClearDynamicMeshSection(InMesh.GetMeshIndex()) && CreateDynamicMesh(InMesh)
1747 Если (!(InMesh.Vertices.Num() == InMesh.Normals.Num()))
1749   Вызывает UE_LOGF(LogAvaDynamicMesh, Warning, "UpdateDynamicMesh %ls %i: Arrays Vertices %i, Normals %i should have same length, invalid array given", *GetMeshName(), InMesh.GetMeshIndex(), InMesh.Vertices.Num(), InMesh.Normals.Num())
1750   Возвращает false
1753 Записывает в InMesh.bUpdateRequired значение false
1756 Вызывает UE::Private::AvaShape::EditMesh(this, [this, InMesh](FDynamicMesh3& EditMesh) { FDynamicMeshNormalOverlay* const NormalOverlay = EditMesh.Attributes()->PrimaryNormals(); auto DoWork = [InMesh, &EditMesh, NormalOverlay](int32 Idx) { // vertices int32 VId = InMesh.VerticeIds[Idx]; EditMesh.SetVertex(VId, InMesh.Vertices[Idx]); // normals int32 NId = InMesh.NormalIds[Idx]; NormalOverlay->SetElement(NId, static_cast<FVector3f>(InMesh.Normals[Idx])); }; if (MeshUpdateContext.IsSet() && MeshUpdateContext->bParallel) { for (int32 Idx = 0; Idx < InMesh.Vertices.Num(); ++Idx) { DoWork(Idx); } } else { ParallelFor(InMesh.Vertices.Num(), DoWork); } } , EDynamicMeshChangeType::MeshVertexChange , EDynamicMeshAttributeChangeFlags::Unknown)
1786 Возвращает true
```

<a id="sym-846732"></a>

## UAvaShapeDynamicMeshBase::UpdateDynamicMesh::__anone6a55e4b0a02

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 1758 · function

```
UAvaShapeDynamicMeshBase::UpdateDynamicMesh::__anone6a55e4b0a02(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 1758–1782

```
1757 Захват лямбды — [this, InMesh]
1759 Объявляет — FDynamicMeshNormalOverlay* const NormalOverlay = EditMesh.Attributes()->PrimaryNormals();
1761 Объявляет — auto DoWork = [InMesh, &EditMesh, NormalOverlay](int32 Idx) { // vertices int32 VId = InMesh.VerticeIds[Idx]; EditMesh.SetVertex(VId, InMesh.Vertices[Idx]); // normals int32 NId = InMesh.NormalIds[Idx]; NormalOverlay->SetElement(NId, static_cast<FVector3f>(InMesh.Normals[Idx])); };
1771 Если (MeshUpdateContext.IsSet() && MeshUpdateContext->bParallel)
1773   Цикл — for (int32 Idx = 0; Idx < InMesh.Vertices.Num(); ++Idx)
1775     Вызывает DoWork(Idx)
1778 Иначе
1780   Вызывает ParallelFor(InMesh.Vertices.Num(), DoWork)
```

<a id="sym-846733"></a>

## UAvaShapeDynamicMeshBase::UpdateDynamicMesh::__anone6a55e4b0a02::__anone6a55e4b0b02

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 1762 · function

```
UAvaShapeDynamicMeshBase::UpdateDynamicMesh::__anone6a55e4b0a02::__anone6a55e4b0b02(int32 Idx)
```

Лямбда AST · строки 1762–1769

```
1761 Захват лямбды — [InMesh, &EditMesh, NormalOverlay]
1764 Объявляет — int32 VId = InMesh.VerticeIds[Idx];
1765 Вызывает EditMesh.SetVertex(VId, InMesh.Vertices[Idx])
1767 Объявляет — int32 NId = InMesh.NormalIds[Idx];
1768 Вызывает NormalOverlay->SetElement(NId, static_cast<FVector3f>(InMesh.Normals[Idx]))
```

<a id="sym-846734"></a>

## UAvaShapeDynamicMeshBase::PostEditChangeProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 1790 · function

```
void UAvaShapeDynamicMeshBase::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 1790–1808

```
1792 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
1794 Объявляет — static const FName ScaledSizeName = GET_MEMBER_NAME_CHECKED(UAvaShapeDynamicMeshBase, UniformScaledSize);
1795 Объявляет — static const FName UsePrimaryMaterialEverywhereName = GET_MEMBER_NAME_CHECKED(UAvaShapeDynamicMeshBase, bUsePrimaryMaterialEverywhere);
1797 Объявляет — const FName MemberPropertyName = PropertyChangedEvent.GetMemberPropertyName();
1798 Объявляет — const FName PropertyName = PropertyChangedEvent.GetPropertyName();
1800 Если (MemberPropertyName.IsEqual(ScaledSizeName))
1802   Вызывает OnScaledSizeChanged()
1804 Иначе
1804   Если (PropertyName.IsEqual(UsePrimaryMaterialEverywhereName))
1806     Вызывает OnUsePrimaryMaterialEverywhereChanged()
```

<a id="sym-846735"></a>

## UAvaShapeDynamicMeshBase::PostEditChangeChainProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 1810 · function

```
void UAvaShapeDynamicMeshBase::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 1810–1910

```
1812 Вызывает Super::PostEditChangeChainProperty(PropertyChangedEvent)
1814 Объявляет — auto GetChainPropertyNames = [](const FPropertyChangedChainEvent& InPropertyChangedEvent)->TArray<FName> { TArray<FName> PropertyNames; FEditPropertyChain::TDoubleLinkedListNode* Node = InPropertyChangedEvent.PropertyChain.GetActiveMemberNode(); while (Node) { const FProperty* Property = Node->GetValue(); if (!Property) { break; } PropertyNames.Add(Property->GetFName()); Node = Node->GetNextNode(); } Algo::Reverse(PropertyNames); return PropertyNames; };
1836 Объявляет — static const FName MeshDatasName = GET_MEMBER_NAME_CHECKED(UAvaShapeDynamicMeshBase, MeshDatas);
1838 Объявляет — TArray<FName> PropertyNames = GetChainPropertyNames(PropertyChangedEvent);
1840 Объявляет — const FName MemberPropertyName = !PropertyNames.IsEmpty() ? PropertyNames.Pop() : NAME_None;
1842 Если (MemberPropertyName == MeshDatasName)
1844   Объявляет — const int32 MeshDatasIndex = PropertyChangedEvent.GetArrayIndex(MeshDatasName.ToString());
1846   Объявляет — const TArray<int32> MeshesIndexes = GetMeshesIndexes().Array();
1847   Если (!MeshesIndexes.IsValidIndex(MeshDatasIndex))
1849     Завершает вызов без значения
1852   Объявляет — const int32 MeshIndex = MeshesIndexes[MeshDatasIndex];
1854   Объявляет — static const FName MaterialTypeName = GET_MEMBER_NAME_CHECKED(FAvaShapeMeshData, MaterialType);
1855   Объявляет — static const FName MaterialName = GET_MEMBER_NAME_CHECKED(FAvaShapeMeshData, Material);
1856   Объявляет — static const FName ParametricMaterialName = GET_MEMBER_NAME_CHECKED(FAvaShapeMeshData, ParametricMaterial);
1857   Объявляет — static const FName UsesPrimaryUVParamsName = GET_MEMBER_NAME_CHECKED(FAvaShapeMeshData, bOverridePrimaryUVParams);
1858   Объявляет — static const FName MaterialUVParamsName = GET_MEMBER_NAME_CHECKED(FAvaShapeMeshData, MaterialUVParams);
1860   Объявляет — const FName MeshSectionProperty = !PropertyNames.IsEmpty() ? PropertyNames.Pop() : NAME_None;
1862   Если (MeshSectionProperty == MaterialTypeName)
1864     Вызывает OnMaterialTypeChanged(MeshIndex)
1866   Иначе
1866     Если (MeshSectionProperty == MaterialName)
1868       Вызывает OnMaterialChanged(MeshIndex)
1870     Иначе
1870       Если (MeshSectionProperty == ParametricMaterialName)
1872         Вызывает MeshDatas[MeshIndex].ParametricMaterial.PostEditChange(PropertyNames)
1874       Иначе
1874         Если (MeshSectionProperty == UsesPrimaryUVParamsName)
1876           Вызывает OnUsesPrimaryUVParamsChanged(MeshIndex)
1878         Иначе
1878           Если (MeshSectionProperty == MaterialUVParamsName)
1880             Объявляет — static const FName AnchorPresetName = GET_MEMBER_NAME_CHECKED(FAvaShapeMaterialUVParameters, AnchorPreset);
1881             Объявляет — static const FName AnchorName = GET_MEMBER_NAME_CHECKED(FAvaShapeMaterialUVParameters, Anchor);
1882             Объявляет — static const FName ScaleName = GET_MEMBER_NAME_CHECKED(FAvaShapeMaterialUVParameters, Scale);
1884             Объявляет — FAvaShapeMaterialUVParameters* UVParams = GetMaterialUVParamsPtr(MeshIndex);
1885             Объявляет — const FName PropertyName = PropertyChangedEvent.GetPropertyName();
1887             Если (PropertyName == AnchorPresetName)
1889               Записывает в UVParams->Anchor значение GetNumericsFromAnchor(UVParams->AnchorPreset)
1891             Иначе
1891               Если (PropertyName == AnchorName)
1893                 Записывает в UVParams->AnchorPreset значение GetAnchorFromNumerics(UVParams->Anchor)
1895               Иначе
1895                 Если (PropertyName == ScaleName)
1897                   Если (UVParams->Scale.X == 0)
1899                     Записывает в UVParams->Scale.X значение 1
1901                   Если (UVParams->Scale.Y == 0)
1903                     Записывает в UVParams->Scale.Y значение 1
1907             Вызывает OnUVParamsChanged(MeshIndex)
```

<a id="sym-846736"></a>

## UAvaShapeDynamicMeshBase::PostEditChangeChainProperty::__anone6a55e4b0c02

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 1815 · function

```
TArray<FName> UAvaShapeDynamicMeshBase::PostEditChangeChainProperty::__anone6a55e4b0c02(const FPropertyChangedChainEvent& InPropertyChangedEvent)
```

Лямбда AST · строки 1815–1834

```
1814 Захват лямбды — []
1816 Объявляет — TArray<FName> PropertyNames;
1817 Объявляет — FEditPropertyChain::TDoubleLinkedListNode* Node = InPropertyChangedEvent.PropertyChain.GetActiveMemberNode();
1819 Цикл с условием — while (Node)
1821   Объявляет — const FProperty* Property = Node->GetValue();
1823   Если (!Property)
1825     Выходит из ближайшего цикла или switch — break;
1828   Вызывает PropertyNames.Add(Property->GetFName())
1829   Записывает в Node значение Node->GetNextNode()
1832 Вызывает Algo::Reverse(PropertyNames)
1833 Возвращает PropertyNames
```

<a id="sym-846737"></a>

## UAvaShapeDynamicMeshBase::PreEditUndo

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 1912 · function

```
void UAvaShapeDynamicMeshBase::PreEditUndo()
```

Передаёт управление Super::PreEditUndo без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1912–1915

```
1914 Вызывает Super::PreEditUndo()
```

<a id="sym-846738"></a>

## UAvaShapeDynamicMeshBase::PostEditUndo

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 1917 · function

```
void UAvaShapeDynamicMeshBase::PostEditUndo()
```

AST · строки 1917–1928

```
1919 Вызывает Super::PostEditUndo()
1921 Вызывает CachedMesh.Reset()
1922 Вызывает ClearDynamicMesh()
1924 Вызывает CachedComponent.Reset()
1926 Записывает в MeshUpdateStatus значение EAvaDynamicMeshUpdateState::UpToDate
1927 Вызывает MarkAllMeshesDirty()
```

<a id="sym-846739"></a>

## UAvaShapeDynamicMeshBase::OnAssetDropped

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 1930 · function

```
void UAvaShapeDynamicMeshBase::OnAssetDropped(UObject * DroppedObj,AActor * TargetActor)
```

AST · строки 1930–1948

```
1932 Если (TargetActor == GetShapeActor())
1934   Если (CheckMaterialSlotChanges())
1937     Объявляет — const FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
1939     Перебор — for (const FName& DetailViewId : FAvaLevelEditorUtils::GetDetailsViewNames())
1941       Если (const TSharedPtr<IDetailsView> DetailView = PropertyModule.FindDetailView(DetailViewId))
1943         Вызывает DetailView->ForceRefresh()
```

<a id="sym-846740"></a>

## UAvaShapeDynamicMeshBase::PostEditImport

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 1950 · function

```
void UAvaShapeDynamicMeshBase::PostEditImport()
```

AST · строки 1950–1966

```
1952 Вызывает Super::PostEditImport()
1955 Вызывает CachedComponent.Reset()
1957 Объявляет — const bool bUseSingleMaterial = bUsePrimaryMaterialEverywhere;
1960 Перебор — for (const int32 MeshIdx : GetMeshesIndexes())
1962   Вызывает OnMaterialTypeChanged(MeshIdx)
1965 Вызывает SetUsePrimaryMaterialEverywhere(bUseSingleMaterial)
```

<a id="sym-846741"></a>

## UAvaShapeDynamicMeshBase::PostDuplicate

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 1968 · function

```
void UAvaShapeDynamicMeshBase::PostDuplicate(EDuplicateMode::Type DuplicateMode)
```

AST · строки 1968–1974

```
1970 Вызывает Super::PostDuplicate(DuplicateMode)
1973 Вызывает CachedComponent.Reset()
```

<a id="sym-846742"></a>

## UAvaShapeDynamicMeshBase::CheckMaterialSlotChanges

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 1977 · function

```
bool UAvaShapeDynamicMeshBase::CheckMaterialSlotChanges()
```

AST · строки 1977–1994

```
1979 Объявляет — const UDynamicMeshComponent* DynMeshComp = GetShapeMeshComponent();
1980 Объявляет — bool bResult = false;
1982 Перебор — for (const int32 SectionIdx : GetMeshesIndexes())
1984   Объявляет — UMaterialInterface* SlotMat = DynMeshComp->GetMaterial(SectionIdx);
1985   Объявляет — const UMaterialInterface* SectionMat = GetMaterial(SectionIdx);
1986   Если (SlotMat != SectionMat)
1988     Записывает в bResult значение true
1989     Вызывает SetMaterial(SectionIdx, SlotMat)
1993 Возвращает bResult
```

<a id="sym-846743"></a>

## UAvaShapeDynamicMeshBase::SetShapeComponentMaterial

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 1996 · function

```
void UAvaShapeDynamicMeshBase::SetShapeComponentMaterial(int32 InMaterialIndex,UMaterialInterface * InNewMaterial)
```

AST · строки 1996–2013

```
1998 Объявляет — UDynamicMeshComponent* ShapeComponent = GetShapeMeshComponent();
2000 Если (!IsValid(ShapeComponent) || InMaterialIndex >= ShapeComponent->GetNumMaterials())
2002   Завершает вызов без значения
2005 Объявляет — const UMaterialInterface* CurrentMaterial = ShapeComponent->GetMaterial(InMaterialIndex);
2007 Если (InNewMaterial == CurrentMaterial)
2009   Завершает вызов без значения
2012 Вызывает ShapeComponent->SetMaterial(InMaterialIndex, InNewMaterial)
```

<a id="sym-846744"></a>

## UAvaShapeDynamicMeshBase::ScaleVertices

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 2015 · function

```
void UAvaShapeDynamicMeshBase::ScaleVertices(const FVector & InScale)
```

AST · строки 2015–2043

```
2017 Если (InScale.IsNearlyZero())
2019   Завершает вызов без значения
2022 Перебор — for (const int32 MeshIndex : GetMeshesIndexes())
2024   Объявляет — FAvaShapeMeshData* MeshData = GetMeshData(MeshIndex);
2026   Перебор — for (FVector& Vertex : MeshData->Mesh.Vertices)
2028     Обновляет Vertex.X операцией *= с InScale.X
2029     Обновляет Vertex.Y операцией *= с InScale.Y
2030     Обновляет Vertex.Z операцией *= с InScale.Z
2033   Записывает в MeshData->MaterialUVParams.bUVsDirty значение true
2036 Перебор — for (FAvaSnapPoint& SnapPoint : LocalSnapPoints)
2038   Обновляет SnapPoint.Location.Y операцией *= с InScale.Y
2039   Обновляет SnapPoint.Location.Z операцией *= с InScale.Z
2042 Вызывает MarkVerticesDirty()
```

<a id="sym-846745"></a>

## UAvaShapeDynamicMeshBase::ScaleVertices

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 2045 · function

```
void UAvaShapeDynamicMeshBase::ScaleVertices(const FVector2D & InScale)
```

AST · строки 2045–2048

```
2047 Вызывает ScaleVertices(FVector(1.f, InScale.X, InScale.Y))
```

<a id="sym-846746"></a>

## UAvaShapeDynamicMeshBase::SetMeshRegenWorldLocation

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 2050 · function

```
void UAvaShapeDynamicMeshBase::SetMeshRegenWorldLocation(const FVector & NewLocation,bool bImmediateUpdate)
```

AST · строки 2050–2054

```
2052 Записывает в MeshRegenWorldLocation значение NewLocation
2053 Вызывает InvalidateSection(bHasNewMeshRegenWorldLocation, bImmediateUpdate)
```

<a id="sym-846747"></a>

## UAvaShapeDynamicMeshBase::ApplyUVsManually

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 2056 · function

```
bool UAvaShapeDynamicMeshBase::ApplyUVsManually(FAvaShapeMesh & InMesh)
```

AST · строки 2056–2107

```
2058 Если (InMesh.TriangleIds.IsEmpty())
2060   Возвращает false
2063 Если (InMesh.VerticeIds.Num() != InMesh.UVs.Num())
2065   Возвращает false
2068 Вызывает InMesh.UVIds.Empty()
2070 Возвращает UE::Private::AvaShape::EditMesh(this, [this, &InMesh](FDynamicMesh3& EditMesh) { FDynamicMeshUVOverlay* const UVOverlay = EditMesh.Attributes()->GetUVLayer(0); // used to quickly find index O(1) instead of O(n) TMap<int32, int32> BaseToOverlayVIDMap; for (int32 Idx = 0; Idx < InMesh.VerticeIds.Num(); Idx++) { FVector2f UV = static_cast<FVector2f>(InMesh.UVs[Idx]); int32 UId = UVOverlay->AppendElement(UV); InMesh.UVIds.Add(UId); BaseToOverlayVIDMap.Add(InMesh.VerticeIds[Idx], UId); } for (int32 TID : InMesh.TriangleIds) { FIndex3i TriVtx = EditMesh.GetTriangle(TID); FIndex3i UVElem; for (int32 j = 0; j < 3; ++j) { const int32* FoundElementID = BaseToOverlayVIDMap.Find(TriVtx[j]); if (FoundElementID == nullptr) { UE_LOGF(LogAvaDynamicMesh, Warning, "ApplyUVsManually %ls %i: vertice id %i for uv is invalid, skipping triangle", *GetMeshName(), InMesh.GetMeshIndex(), TriVtx[j]); break; } else { UVElem[j] = *FoundElementID; } } UVOverlay->SetTriangle(TID, UVElem); } } , EDynamicMeshChangeType::AttributeEdit , EDynamicMeshAttributeChangeFlags::UVs)
```

<a id="sym-846748"></a>

## UAvaShapeDynamicMeshBase::ApplyUVsManually::__anone6a55e4b0d02

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 2072 · function

```
UAvaShapeDynamicMeshBase::ApplyUVsManually::__anone6a55e4b0d02(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 2072–2104

```
2071 Захват лямбды — [this, &InMesh]
2073 Объявляет — FDynamicMeshUVOverlay* const UVOverlay = EditMesh.Attributes()->GetUVLayer(0);
2076 Объявляет — TMap<int32, int32> BaseToOverlayVIDMap;
2077 Цикл — for (int32 Idx = 0; Idx < InMesh.VerticeIds.Num(); Idx++)
2079   Объявляет — FVector2f UV = static_cast<FVector2f>(InMesh.UVs[Idx]);
2080   Объявляет — int32 UId = UVOverlay->AppendElement(UV);
2081   Вызывает InMesh.UVIds.Add(UId)
2082   Вызывает BaseToOverlayVIDMap.Add(InMesh.VerticeIds[Idx], UId)
2085 Перебор — for (int32 TID : InMesh.TriangleIds)
2087   Объявляет — FIndex3i TriVtx = EditMesh.GetTriangle(TID);
2088   Объявляет — FIndex3i UVElem;
2089   Цикл — for (int32 j = 0; j < 3; ++j)
2091     Объявляет — const int32* FoundElementID = BaseToOverlayVIDMap.Find(TriVtx[j]);
2092     Если (FoundElementID == nullptr)
2094       Вызывает UE_LOGF(LogAvaDynamicMesh, Warning, "ApplyUVsManually %ls %i: vertice id %i for uv is invalid, skipping triangle", *GetMeshName(), InMesh.GetMeshIndex(), TriVtx[j])
2095       Выходит из ближайшего цикла или switch — break;
2097     Иначе
2099       Записывает в UVElem[j] значение *FoundElementID
2102   Вызывает UVOverlay->SetTriangle(TID, UVElem)
```

<a id="sym-846749"></a>

## UAvaShapeDynamicMeshBase::ApplyUVsPlanarProjection

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 2109 · function

```
bool UAvaShapeDynamicMeshBase::ApplyUVsPlanarProjection(FAvaShapeMesh & InMesh,FRotator PlaneRotation,FVector2D PlaneSize)
```

AST · строки 2109–2142

```
2111 Если (InMesh.TriangleIds.IsEmpty())
2113   Возвращает false
2116 Возвращает UE::Private::AvaShape::EditMesh(this, [this, &InMesh, PlaneRotation, PlaneSize](FDynamicMesh3& EditMesh) { const FTransform PlaneTransform(PlaneRotation, FVector(0), FVector(PlaneSize.X, PlaneSize.Y, 0)); FDynamicMeshUVOverlay* UVOverlay = EditMesh.Attributes()->GetUVLayer(0); FDynamicMeshUVEditor UVEditor(&EditMesh, UVOverlay); const FFrame3d ProjectionFrame(PlaneTransform); const FVector Scale = PlaneTransform.GetScale3D(); const FVector2d Dimensions(Scale.X, Scale.Y); FUVEditResult Result; UVEditor.SetTriangleUVsFromPlanarProjection(InMesh.TriangleIds, [](const FVector3d& Pos) { return Pos; }, ProjectionFrame, Dimensions, &Result); InMesh.UVIds = Result.NewUVElements; // copy generated uv to cache InMesh.UVs.Empty(); for(const int32 UId : InMesh.UVIds) { InMesh.UVs.Add(static_cast<FVector2D>(UVOverlay->GetElement(UId))); } } , EDynamicMeshChangeType::AttributeEdit , EDynamicMeshAttributeChangeFlags::UVs)
```

<a id="sym-846750"></a>

## UAvaShapeDynamicMeshBase::ApplyUVsPlanarProjection::__anone6a55e4b0e02

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 2118 · function

```
UAvaShapeDynamicMeshBase::ApplyUVsPlanarProjection::__anone6a55e4b0e02(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 2118–2139

```
2117 Захват лямбды — [this, &InMesh, PlaneRotation, PlaneSize]
2119 Объявляет — const FTransform PlaneTransform(PlaneRotation, FVector(0), FVector(PlaneSize.X, PlaneSize.Y, 0));
2120 Объявляет — FDynamicMeshUVOverlay* UVOverlay = EditMesh.Attributes()->GetUVLayer(0);
2121 Объявляет — FDynamicMeshUVEditor UVEditor(&EditMesh, UVOverlay);
2122 Объявляет — const FFrame3d ProjectionFrame(PlaneTransform);
2123 Объявляет — const FVector Scale = PlaneTransform.GetScale3D();
2124 Объявляет — const FVector2d Dimensions(Scale.X, Scale.Y);
2125 Объявляет — FUVEditResult Result;
2127 Вызывает UVEditor.SetTriangleUVsFromPlanarProjection(InMesh.TriangleIds, [](const FVector3d& Pos) { return Pos; }, ProjectionFrame, Dimensions, &Result)
2131 Записывает в InMesh.UVIds значение Result.NewUVElements
2134 Вызывает InMesh.UVs.Empty()
2135 Перебор — for(const int32 UId : InMesh.UVIds)
2137   Вызывает InMesh.UVs.Add(static_cast<FVector2D>(UVOverlay->GetElement(UId)))
```

<a id="sym-846751"></a>

## UAvaShapeDynamicMeshBase::ApplyUVsPlanarProjection::__anone6a55e4b0e02::__anone6a55e4b0f02

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 2127 · function

```
UAvaShapeDynamicMeshBase::ApplyUVsPlanarProjection::__anone6a55e4b0e02::__anone6a55e4b0f02(const FVector3d& Pos)
```

Лямбда AST · строки 2127–2129

```
2127 Захват лямбды — []
2128 Возвращает Pos
```

<a id="sym-846752"></a>

## UAvaShapeDynamicMeshBase::ApplyUVsBoxProjection

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 2144 · function

```
bool UAvaShapeDynamicMeshBase::ApplyUVsBoxProjection(FAvaShapeMesh & InMesh,FRotator BoxRotation,FVector BoxSize)
```

AST · строки 2144–2175

```
2146 Если (InMesh.TriangleIds.IsEmpty())
2148   Возвращает false
2151 Возвращает UE::Private::AvaShape::EditMesh(this, [this, &InMesh, BoxRotation, BoxSize](FDynamicMesh3& EditMesh) { const FTransform PlaneTransform(BoxRotation, FVector(0), BoxSize); FDynamicMeshUVOverlay* UVOverlay = EditMesh.Attributes()->GetUVLayer(0); FDynamicMeshUVEditor UVEditor(&EditMesh, UVOverlay); const FFrame3d ProjectionFrame(PlaneTransform); FUVEditResult Result; UVEditor.SetTriangleUVsFromBoxProjection(InMesh.TriangleIds, [this](const FVector3d& Pos) { return Pos; }, ProjectionFrame, BoxSize, 2, &Result); InMesh.UVIds = Result.NewUVElements; // copy generated uv to cache InMesh.UVs.Empty(); for (const int32 UId : InMesh.UVIds) { InMesh.UVs.Add(static_cast<FVector2D>(UVOverlay->GetElement(UId))); } } , EDynamicMeshChangeType::AttributeEdit , EDynamicMeshAttributeChangeFlags::UVs)
```

<a id="sym-846753"></a>

## UAvaShapeDynamicMeshBase::ApplyUVsBoxProjection::__anone6a55e4b1002

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 2153 · function

```
UAvaShapeDynamicMeshBase::ApplyUVsBoxProjection::__anone6a55e4b1002(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 2153–2172

```
2152 Захват лямбды — [this, &InMesh, BoxRotation, BoxSize]
2154 Объявляет — const FTransform PlaneTransform(BoxRotation, FVector(0), BoxSize);
2155 Объявляет — FDynamicMeshUVOverlay* UVOverlay = EditMesh.Attributes()->GetUVLayer(0);
2156 Объявляет — FDynamicMeshUVEditor UVEditor(&EditMesh, UVOverlay);
2157 Объявляет — const FFrame3d ProjectionFrame(PlaneTransform);
2158 Объявляет — FUVEditResult Result;
2160 Вызывает UVEditor.SetTriangleUVsFromBoxProjection(InMesh.TriangleIds, [this](const FVector3d& Pos) { return Pos; }, ProjectionFrame, BoxSize, 2, &Result)
2164 Записывает в InMesh.UVIds значение Result.NewUVElements
2167 Вызывает InMesh.UVs.Empty()
2168 Перебор — for (const int32 UId : InMesh.UVIds)
2170   Вызывает InMesh.UVs.Add(static_cast<FVector2D>(UVOverlay->GetElement(UId)))
```

<a id="sym-846754"></a>

## UAvaShapeDynamicMeshBase::ApplyUVsBoxProjection::__anone6a55e4b1002::__anone6a55e4b1102

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 2160 · function

```
UAvaShapeDynamicMeshBase::ApplyUVsBoxProjection::__anone6a55e4b1002::__anone6a55e4b1102(const FVector3d& Pos)
```

Лямбда AST · строки 2160–2162

```
2160 Захват лямбды — [this]
2161 Возвращает Pos
```

<a id="sym-846755"></a>

## UAvaShapeDynamicMeshBase::ApplyUVsTransform

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 2177 · function

```
bool UAvaShapeDynamicMeshBase::ApplyUVsTransform(FAvaShapeMesh & InMesh,FAvaShapeMaterialUVParameters & InParams,FVector2D ShapeSize,FVector2D UVOffset,float UVFixRotation)
```

AST · строки 2177–2187

```
2179 Объявляет — bool bResult = true;
2180 Возвращает UE::Private::AvaShape::EditMesh(this, [InMesh, InParams, ShapeSize, UVOffset, UVFixRotation, &bResult](FDynamicMesh3& EditMesh) { bResult = UE::AvaShapes::TransformMeshUVs(EditMesh, InMesh.UVIds, InParams, ShapeSize, UVOffset, UVFixRotation); } , EDynamicMeshChangeType::AttributeEdit , EDynamicMeshAttributeChangeFlags::UVs) && bResult
```

<a id="sym-846756"></a>

## UAvaShapeDynamicMeshBase::ApplyUVsTransform::__anone6a55e4b1202

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 2182 · function

```
UAvaShapeDynamicMeshBase::ApplyUVsTransform::__anone6a55e4b1202(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 2182–2184

```
2181 Захват лямбды — [InMesh, InParams, ShapeSize, UVOffset, UVFixRotation, &bResult]
2183 Записывает в bResult значение UE::AvaShapes::TransformMeshUVs(EditMesh, InMesh.UVIds, InParams, ShapeSize, UVOffset, UVFixRotation)
```

<a id="sym-846757"></a>

## UAvaShapeDynamicMeshBase::SetRunAsync

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 2189 · function

```
void UAvaShapeDynamicMeshBase::SetRunAsync(bool bInAsync)
```

Выполняет присваивание bRunAsync из bInAsync. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2189–2192

```
2191 Записывает в bRunAsync значение bInAsync
```

<a id="sym-846758"></a>

## UAvaShapeDynamicMeshBase::OnParametricMaterialChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 2194 · function

```
void UAvaShapeDynamicMeshBase::OnParametricMaterialChanged(const FAvaShapeParametricMaterial & InMaterial)
```

AST · строки 2194–2204

```
2196 Перебор — for (const int32 Index : GetMeshesIndexes())
2198   Если (GetParametricMaterialPtr(Index) == &InMaterial && GetMaterialType(Index) == EMaterialType::Parametric)
2200     Вызывает OnParametricMaterialChanged(Index)
2201     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-846759"></a>

## UAvaShapeDynamicMeshBase::OnParametricMaterialParameterChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 2206 · function

```
void UAvaShapeDynamicMeshBase::OnParametricMaterialParameterChanged(const FAvaShapeParametricMaterial & InMaterial)
```

AST · строки 2206–2216

```
2208 Перебор — for (const int32 Index : GetMeshesIndexes())
2210   Если (GetParametricMaterialPtr(Index) == &InMaterial && GetMaterialType(Index) == EMaterialType::Parametric)
2212     Вызывает OnParametricMaterialChanged(Index)
2213     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-846760"></a>

## UAvaShapeDynamicMeshBase::RestoreCachedMesh

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 2218 · function

```
void UAvaShapeDynamicMeshBase::RestoreCachedMesh(bool bInReset)
```

AST · строки 2218–2238

```
2220 Если (CachedMesh.IsSet())
2222   Вызывает UE::Private::AvaShape::EditMesh(this, [this, bInReset](FDynamicMesh3& EditMesh) { if (bInReset) { EditMesh = MoveTemp(CachedMesh.GetValue()); CachedMesh.Reset(); } else { EditMesh = CachedMesh.GetValue(); } } , EDynamicMeshChangeType::GeneralEdit , EDynamicMeshAttributeChangeFlags::Unknown)
```

<a id="sym-846761"></a>

## UAvaShapeDynamicMeshBase::RestoreCachedMesh::__anone6a55e4b1302

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 2224 · function

```
UAvaShapeDynamicMeshBase::RestoreCachedMesh::__anone6a55e4b1302(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 2224–2234

```
2223 Захват лямбды — [this, bInReset]
2225 Если (bInReset)
2227   Записывает в EditMesh значение MoveTemp(CachedMesh.GetValue())
2228   Вызывает CachedMesh.Reset()
2230 Иначе
2232   Записывает в EditMesh значение CachedMesh.GetValue()
```

<a id="sym-846762"></a>

## UAvaShapeDynamicMeshBase::SaveCachedMesh

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 2240 · function

```
void UAvaShapeDynamicMeshBase::SaveCachedMesh()
```

AST · строки 2240–2249

```
2242 Если (const UDynamicMeshComponent* DynamicMeshComponent = GetShapeMeshComponent())
2244   Вызывает DynamicMeshComponent->ProcessMesh([this](const FDynamicMesh3& Mesh) { CachedMesh = Mesh; })
```

<a id="sym-846763"></a>

## UAvaShapeDynamicMeshBase::SaveCachedMesh::__anone6a55e4b1402

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 2245 · function

```
UAvaShapeDynamicMeshBase::SaveCachedMesh::__anone6a55e4b1402(const FDynamicMesh3& Mesh)
```

Лямбда AST · строки 2245–2247

```
2244 Захват лямбды — [this]
2246 Записывает в CachedMesh значение Mesh
```

<a id="sym-846764"></a>

## UAvaShapeDynamicMeshBase::CreateUVs

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 2251 · function

```
bool UAvaShapeDynamicMeshBase::CreateUVs(FAvaShapeMesh & InMesh,FAvaShapeMaterialUVParameters & InParams)
```

AST · строки 2251–2254

```
2253 Возвращает ApplyUVsTransform(InMesh, InParams, FVector2D(1, 1), FVector2D(0, 0))
```

<a id="sym-846765"></a>

## UAvaShapeDynamicMeshBase::InvalidateSection

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 2256 · function

```
void UAvaShapeDynamicMeshBase::InvalidateSection(bool & bInvalidatedSection,bool bRequireUpdate)
```

AST · строки 2256–2264

```
2258 Записывает в bInvalidatedSection значение true
2260 Если (bRequireUpdate)
2262   Вызывает RequestUpdate()
```

<a id="sym-846766"></a>

## UAvaShapeDynamicMeshBase::RegisterMesh

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 2266 · function

```
bool UAvaShapeDynamicMeshBase::RegisterMesh(FAvaShapeMeshData & NewMeshData)
```

AST · строки 2266–2279

```
2268 Если (MeshDatas.Contains(NewMeshData.GetMeshIndex()))
2270   Вызывает UE_LOGF(LogAvaDynamicMesh, Warning, "RegisterMesh %ls %i : Already contains mesh cannot add again", *GetMeshName(), NewMeshData.GetMeshIndex())
2271   Возвращает false
2274 Вызывает MeshDatas.Add(NewMeshData.GetMeshIndex(), NewMeshData)
2276 Вызывает OnRegisteredMesh(NewMeshData.GetMeshIndex())
2278 Возвращает true
```

<a id="sym-846767"></a>

## UAvaShapeDynamicMeshBase::GetMeshData

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 2281 · function

```
const FAvaShapeMeshData * UAvaShapeDynamicMeshBase::GetMeshData(int32 InMeshIndex) const
```

Возвращает результат MeshDatas.Find с аргументами InMeshIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2281–2284

```
2283 Возвращает MeshDatas.Find(InMeshIndex)
```

<a id="sym-846768"></a>

## UAvaShapeDynamicMeshBase::GetMeshData

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 2286 · function

```
FAvaShapeMeshData * UAvaShapeDynamicMeshBase::GetMeshData(int32 InMeshIndex)
```

Возвращает результат MeshDatas.Find с аргументами InMeshIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2286–2289

```
2288 Возвращает MeshDatas.Find(InMeshIndex)
```

<a id="sym-846769"></a>

## UAvaShapeDynamicMeshBase::IsMeshVisible

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 2291 · function

```
bool UAvaShapeDynamicMeshBase::IsMeshVisible(int32 MeshIndex)
```

AST · строки 2291–2299

```
2293 Если (const FAvaShapeMeshData* MeshData = GetMeshData(MeshIndex))
2295   Возвращает MeshData->bMeshVisible
2298 Возвращает true
```

<a id="sym-846770"></a>

## UAvaShapeDynamicMeshBase::GetMeshesIndexes

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 2301 · function

```
TSet<int32> UAvaShapeDynamicMeshBase::GetMeshesIndexes() const
```

AST · строки 2301–2306

```
2303 Объявляет — TSet<int32> MeshIndexes;
2304 Вызывает MeshDatas.GetKeys(MeshIndexes)
2305 Возвращает MeshIndexes
```

<a id="sym-846771"></a>

## UAvaShapeDynamicMeshBase::IsMeshDirty

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 2308 · function

```
bool UAvaShapeDynamicMeshBase::IsMeshDirty(int32 MeshIndex)
```

AST · строки 2308–2316

```
2310 Если (const FAvaShapeMeshData* MeshData = GetMeshData(MeshIndex))
2312   Возвращает MeshData->bMeshDirty
2315 Возвращает false
```

<a id="sym-846772"></a>

## UAvaShapeDynamicMeshBase::MarkMeshDirty

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 2318 · function

```
void UAvaShapeDynamicMeshBase::MarkMeshDirty(int32 MeshIndex)
```

AST · строки 2318–2330

```
2320 Если (bAllMeshDirty && bAnyMeshDirty)
2322   Завершает вызов без значения
2325 Если (FAvaShapeMeshData* MeshData = GetMeshData(MeshIndex))
2327   Записывает в MeshData->bMeshDirty значение true
2328   Вызывает InvalidateSection(bAnyMeshDirty)
```

<a id="sym-846773"></a>

## UAvaShapeDynamicMeshBase::MarkAllMeshesDirty

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 2332 · function

```
void UAvaShapeDynamicMeshBase::MarkAllMeshesDirty()
```

AST · строки 2332–2341

```
2334 Перебор — for (TPair<int32, FAvaShapeMeshData>& MeshData : MeshDatas)
2336   Записывает в MeshData.Value.bMeshDirty значение true
2339 Вызывает InvalidateSection(bAnyMeshDirty, false)
2340 Вызывает InvalidateSection(bAllMeshDirty)
```

<a id="sym-846774"></a>

## UAvaShapeDynamicMeshBase::MarkVerticesDirty

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 2343 · function

```
void UAvaShapeDynamicMeshBase::MarkVerticesDirty()
```

Передаёт управление InvalidateSection с аргументами bVerticesDirty. Сам вызов записан как отдельная инструкция.

AST · строки 2343–2346

```
2345 Вызывает InvalidateSection(bVerticesDirty)
```

<a id="sym-846775"></a>

## UAvaShapeDynamicMeshBase::GetMeshSectionName

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 2348 · function

```
FName UAvaShapeDynamicMeshBase::GetMeshSectionName(int32 InMeshIndex) const
```

AST · строки 2348–2356

```
2350 Если (const FAvaShapeMeshData* MeshData = GetMeshData(InMeshIndex))
2352   Возвращает MeshData->MeshName
2355 Возвращает FName()
```

<a id="sym-846776"></a>

## UAvaShapeDynamicMeshBase::GetMeshSectionNames

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 2358 · function

```
TArray<FName> UAvaShapeDynamicMeshBase::GetMeshSectionNames() const
```

AST · строки 2358–2370

```
2360 Объявляет — TArray<FName> Names;
2361 Объявляет — const TSet<int32> Keys = GetMeshesIndexes();
2363 Перебор — for (const int32 MeshIndex : Keys)
2365   Объявляет — const FAvaShapeMeshData* MeshData = GetMeshData(MeshIndex);
2366   Вызывает Names.Add(MeshData->MeshName)
2369 Возвращает Names
```

<a id="sym-846777"></a>

## UAvaShapeDynamicMeshBase::GetMeshDataMaterials

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 2372 · function

```
const TArray<UMaterialInterface * > UAvaShapeDynamicMeshBase::GetMeshDataMaterials()
```

AST · строки 2372–2383

```
2374 Объявляет — TArray<UMaterialInterface*> Materials;
2375 Объявляет — const TSet<int32> Keys = GetMeshesIndexes();
2377 Перебор — for (const int32 MeshIndex : Keys)
2379   Вызывает Materials.Add(GetMaterial(MeshIndex))
2382 Возвращает Materials
```

<a id="sym-846778"></a>

## UAvaShapeDynamicMeshBase::InitializeDynamicMesh

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 2385 · function

```
void UAvaShapeDynamicMeshBase::InitializeDynamicMesh()
```

AST · строки 2385–2423

```
2387 Объявляет — UDynamicMeshComponent* const MeshComponent = CachedComponent.Get();
2388 Если (!MeshComponent)
2390   Завершает вызов без значения
2393 Вызывает UE::Private::AvaShape::EditMesh(this, [this](FDynamicMesh3& EditMesh) { EditMesh.Clear(); // for sections EditMesh.EnableTriangleGroups(); // for materials, tangents, uv, colors EditMesh.EnableAttributes(); EditMesh.Attributes()->EnableMaterialID(); EditMesh.Attributes()->GetMaterialID()->SetName(FName(GetMeshName())); EditMesh.Attributes()->EnableTangents(); // set name for PolyGroup layers EditMesh.Attributes()->SetNumPolygroupLayers(MeshDatas.Num()); for (int32 Idx = 0; Idx < MeshDatas.Num(); Idx++) { const FName DataName = GetMeshSectionName(Idx); EditMesh.Attributes()->GetPolygroupLayer(Idx)->SetName(DataName); } EditMesh.Attributes()->SetNumUVLayers(1); EditMesh.Attributes()->EnablePrimaryColors(); CachedMesh = EditMesh; } , EDynamicMeshChangeType::GeneralEdit , EDynamicMeshAttributeChangeFlags::Unknown)
2422 Вызывает MeshComponent->TransformUpdated.AddUObject(this, &UAvaShapeDynamicMeshBase::OnMeshTransformChanged)
```

<a id="sym-846779"></a>

## UAvaShapeDynamicMeshBase::InitializeDynamicMesh::__anone6a55e4b1502

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 2395 · function

```
UAvaShapeDynamicMeshBase::InitializeDynamicMesh::__anone6a55e4b1502(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 2395–2418

```
2394 Захват лямбды — [this]
2396 Вызывает EditMesh.Clear()
2399 Вызывает EditMesh.EnableTriangleGroups()
2402 Вызывает EditMesh.EnableAttributes()
2403 Вызывает EditMesh.Attributes()->EnableMaterialID()
2404 Вызывает EditMesh.Attributes()->GetMaterialID()->SetName(FName(GetMeshName()))
2405 Вызывает EditMesh.Attributes()->EnableTangents()
2408 Вызывает EditMesh.Attributes()->SetNumPolygroupLayers(MeshDatas.Num())
2409 Цикл — for (int32 Idx = 0; Idx < MeshDatas.Num(); Idx++)
2411   Объявляет — const FName DataName = GetMeshSectionName(Idx);
2412   Вызывает EditMesh.Attributes()->GetPolygroupLayer(Idx)->SetName(DataName)
2414 Вызывает EditMesh.Attributes()->SetNumUVLayers(1)
2415 Вызывает EditMesh.Attributes()->EnablePrimaryColors()
2417 Записывает в CachedMesh значение EditMesh
```

<a id="sym-846780"></a>

## UAvaShapeDynamicMeshBase::GetLocalSnapPoints

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 2425 · function

```
TArray<FAvaSnapPoint> UAvaShapeDynamicMeshBase::GetLocalSnapPoints() const
```

AST · строки 2425–2476

```
2427 Объявляет — TArray<FAvaSnapPoint> SnapPoints;
2429 Если (!GetShapeMeshComponent())
2431   Возвращает SnapPoints
2434 Объявляет — AActor* Actor = GetShapeActor();
2436 Если (!Actor)
2438   Возвращает SnapPoints
2441 Объявляет — const FTransform ShapeTransform = GetTransform();
2442 Объявляет — const FVector ShapeScale = ShapeTransform.GetScale3D();
2444 Перебор — for (const FAvaSnapPoint& LocalSnapPoint : LocalSnapPoints)
2446   Объявляет — FAvaSnapPoint SnapPoint = LocalSnapPoint;
2447   Записывает в SnapPoint.Outer значение Actor
2448   Обновляет SnapPoint.Location операцией *= с ShapeScale
2449   Вызывает SnapPoints.Add(SnapPoint)
2452 Объявляет — const FVector CurSize3D = GetSize3D();
2454 Если (CurSize3D.X != 0)
2456   Перебор — for (const FAvaSnapPoint& LocalSnapPoint : LocalSnapPoints)
2458     Объявляет — FAvaSnapPoint SnapPoint = LocalSnapPoint;
2459     Записывает в SnapPoint.Outer значение Actor
2460     Записывает в SnapPoint.Location.X значение GetSize3D().X / 2.f
2461     Обновляет SnapPoint.Location операцией *= с ShapeScale
2462     Вызывает SnapPoints.Add(SnapPoint)
2465   Перебор — for (const FAvaSnapPoint& LocalSnapPoint : LocalSnapPoints)
2467     Объявляет — FAvaSnapPoint SnapPoint = LocalSnapPoint;
2468     Записывает в SnapPoint.Outer значение Actor
2469     Записывает в SnapPoint.Location.X значение GetSize3D().X
2470     Обновляет SnapPoint.Location операцией *= с ShapeScale
2471     Вызывает SnapPoints.Add(SnapPoint)
2475 Возвращает SnapPoints
```

<a id="sym-846781"></a>

## UAvaShapeDynamicMeshBase::GetLocalSnapPoints

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 2478 · function

```
void UAvaShapeDynamicMeshBase::GetLocalSnapPoints(TArray<FAvaSnapPoint> & Points) const
```

AST · строки 2478–2481

```
2480 Вызывает Points.Append(GetLocalSnapPoints())
```

<a id="sym-846782"></a>

## UAvaShapeDynamicMeshBase::GetTransform

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 2483 · function

```
FTransform UAvaShapeDynamicMeshBase::GetTransform() const
```

AST · строки 2483–2498

```
2485 Если (const USceneComponent* DynMeshComp = GetShapeMeshComponent())
2487   Объявляет — FTransform MeshTransform = DynMeshComp->GetComponentTransform();
2489   Если (HasMeshRegenWorldLocation())
2491     Вызывает MeshTransform.SetLocation(GetMeshRegenWorldLocation())
2494   Возвращает MeshTransform
2497 Возвращает FTransform::Identity
```

<a id="sym-846783"></a>

## UAvaShapeDynamicMeshBase::ClearDynamicMeshSection

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 2500 · function

```
bool UAvaShapeDynamicMeshBase::ClearDynamicMeshSection(int32 MeshIndex)
```

AST · строки 2500–2525

```
2502 Объявляет — FAvaShapeMeshData* MeshData = GetMeshData(MeshIndex);
2504 Если (!MeshData)
2506   Возвращает false
2509 Возвращает UE::Private::AvaShape::EditMesh(this, [this, &MeshData](FDynamicMesh3& EditMesh) { for (const int32 TId : MeshData->Mesh.TriangleIds) { if(EditMesh.IsTriangle(TId)) { EditMesh.RemoveTriangle(TId); } } // empty ids arrays MeshData->Mesh.ClearIds(); } , EDynamicMeshChangeType::GeneralEdit , EDynamicMeshAttributeChangeFlags::MeshTopology)
```

<a id="sym-846784"></a>

## UAvaShapeDynamicMeshBase::ClearDynamicMeshSection::__anone6a55e4b1602

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 2511 · function

```
UAvaShapeDynamicMeshBase::ClearDynamicMeshSection::__anone6a55e4b1602(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 2511–2522

```
2510 Захват лямбды — [this, &MeshData]
2512 Перебор — for (const int32 TId : MeshData->Mesh.TriangleIds)
2514   Если (EditMesh.IsTriangle(TId))
2516     Вызывает EditMesh.RemoveTriangle(TId)
2521 Вызывает MeshData->Mesh.ClearIds()
```

<a id="sym-846785"></a>

## UAvaShapeDynamicMeshBase::ClearDynamicMesh

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 2527 · function

```
bool UAvaShapeDynamicMeshBase::ClearDynamicMesh()
```

AST · строки 2527–2557

```
2529 Объявляет — const bool bResult = UE::Private::AvaShape::EditMesh(this, [this](FDynamicMesh3& EditMesh) { for (const int32 TId : EditMesh.TriangleIndicesItr()) { if(EditMesh.IsTriangle(TId)) { EditMesh.RemoveTriangle(TId); } } } , EDynamicMeshChangeType::GeneralEdit , EDynamicMeshAttributeChangeFlags::MeshTopology);
2543 Если (!bResult)
2545   Возвращает false
2548 Перебор — for(const int32 MeshIdx : GetMeshesIndexes())
2550   Если (FAvaShapeMeshData* MeshData = GetMeshData(MeshIdx))
2552     Вызывает MeshData->Mesh.ClearIds()
2556 Возвращает true
```

<a id="sym-846786"></a>

## UAvaShapeDynamicMeshBase::ClearDynamicMesh::__anone6a55e4b1702

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 2531 · function

```
UAvaShapeDynamicMeshBase::ClearDynamicMesh::__anone6a55e4b1702(FDynamicMesh3& EditMesh)
```

Лямбда AST · строки 2531–2539

```
2530 Захват лямбды — [this]
2532 Перебор — for (const int32 TId : EditMesh.TriangleIndicesItr())
2534   Если (EditMesh.IsTriangle(TId))
2536     Вызывает EditMesh.RemoveTriangle(TId)
```

<a id="sym-846787"></a>

## UAvaShapeDynamicMeshBase::ExportToStaticMesh

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 2559 · function

```
bool UAvaShapeDynamicMeshBase::ExportToStaticMesh(UStaticMesh * DestinationMesh)
```

AST · строки 2559–2598

```
2561 Если (!DestinationMesh || !GetShapeMeshComponent())
2563   Возвращает false
2566 Объявляет — UDynamicMesh* SourceMesh = GetShapeMeshComponent()->GetDynamicMesh();
2569 Объявляет — FGeometryScriptCopyMeshToAssetOptions AssetOptions;
2570 Записывает в AssetOptions.bReplaceMaterials значение true
2571 Записывает в AssetOptions.bEnableRecomputeNormals значение false
2572 Записывает в AssetOptions.bEnableRecomputeTangents значение false
2573 Записывает в AssetOptions.bEnableRemoveDegenerates значение true
2574 Записывает в AssetOptions.NewMaterialSlotNames значение GetMeshSectionNames()
2577 Объявляет — UMaterial* DefaultMaterial = LoadObject<UMaterial>(nullptr, TEXT("/Script/Engine.Material'/Engine/EngineMaterials/WorldGridMaterial.WorldGridMaterial'"));
2578 Перебор — for (UMaterialInterface* Material : GetMeshDataMaterials())
2580   Если (IsValid(Material) && Material->IsAsset())
2582     Вызывает AssetOptions.NewMaterials.Add(Material)
2584   Иначе
2586     Вызывает AssetOptions.NewMaterials.Add(DefaultMaterial)
2591 Объявляет — FGeometryScriptMeshWriteLOD TargetLOD;
2592 Записывает в TargetLOD.LODIndex значение 0
2594 Объявляет — EGeometryScriptOutcomePins OutResult;
2595 Вызывает UGeometryScriptLibrary_StaticMeshFunctions::CopyMeshToStaticMesh(SourceMesh, DestinationMesh, AssetOptions, TargetLOD, OutResult)
2596 Записывает в DestinationMesh->GetBodySetup()->AggGeom значение CachedComponent->GetBodySetup()->AggGeom
2597 Возвращает OutResult == EGeometryScriptOutcomePins::Success
```

<a id="sym-846788"></a>

## UAvaShapeDynamicMeshBase::OnColorPicked

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 2600 · function

```
void UAvaShapeDynamicMeshBase::OnColorPicked(const FAvaColorChangeData & InNewColorData)
```

AST · строки 2600–2664

```
2602 Объявляет — constexpr int32 MeshIndex = MESH_INDEX_PRIMARY;
2604 Объявляет — const FAvaShapeMeshData* const MeshData = GetMeshData(MeshIndex);
2605 Если (!MeshData || MeshData->MaterialType != EMaterialType::Parametric)
2607   Завершает вызов без значения
2610 Объявляет — FAvaShapeParametricMaterial* const ParametricMaterial = GetParametricMaterialPtr(MeshIndex);
2611 Если (!ParametricMaterial)
2613   Завершает вызов без значения
2616 Объявляет — EAvaShapeParametricMaterialStyle NewMaterialStyle = ParametricMaterial->GetStyle();
2619 Выбор ветви — switch (InNewColorData.ColorStyle)
2621   Ветка EAvaColorStyle::Solid
2622     Записывает в NewMaterialStyle значение EAvaShapeParametricMaterialStyle::Solid
2623     Выходит из ближайшего цикла или switch — break;
2625   Ветка EAvaColorStyle::LinearGradient
2626     Записывает в NewMaterialStyle значение EAvaShapeParametricMaterialStyle::LinearGradient
2627     Выходит из ближайшего цикла или switch — break;
2629   Ветка default
2631     Выходит из ближайшего цикла или switch — break;
2634 Объявляет — const bool bUnlitChanged = ParametricMaterial->GetUseUnlitMaterial() != InNewColorData.bIsUnlit;
2636 Объявляет — const bool bAnythingToChange = NewMaterialStyle != ParametricMaterial->GetStyle() || ParametricMaterial->GetPrimaryColor() != InNewColorData.PrimaryColor || ParametricMaterial->GetSecondaryColor() != InNewColorData.SecondaryColor || bUnlitChanged;
2641 Если (!bAnythingToChange)
2643   Завершает вызов без значения
2646 Ветка препроцессора — #if WITH_EDITOR
2647   Вызывает Modify()
2650 Вызывает ParametricMaterial->SetPrimaryColor(InNewColorData.PrimaryColor)
2651 Вызывает ParametricMaterial->SetSecondaryColor(InNewColorData.SecondaryColor)
2652 Вызывает ParametricMaterial->SetStyle(NewMaterialStyle)
2654 Если (bUnlitChanged)
2656   Вызывает ParametricMaterial->SetUseUnlitMaterial(InNewColorData.bIsUnlit)
2659   Вызывает OnParametricMaterialChanged(MeshIndex)
2663 Вызывает MarkMeshRenderStateDirty()
```

<a id="sym-846789"></a>

## UAvaShapeDynamicMeshBase::GetActiveColor

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 2666 · function

```
FAvaColorChangeData UAvaShapeDynamicMeshBase::GetActiveColor() const
```

AST · строки 2666–2701

```
2668 Объявляет — FAvaColorChangeData ActiveColor = {EAvaColorStyle::None, FLinearColor::White, FLinearColor::White, /* bIsUnlit */ true};
2669 Объявляет — const FAvaShapeMeshData* MeshData = GetMeshData(MESH_INDEX_PRIMARY);
2671 Если (!MeshData)
2673   Возвращает ActiveColor
2676 Если (MeshData->MaterialType != EMaterialType::Parametric)
2678   Возвращает ActiveColor
2681 Выбор ветви — switch (MeshData->ParametricMaterial.GetStyle())
2683   Ветка EAvaShapeParametricMaterialStyle::Solid
2684     Записывает в ActiveColor.ColorStyle значение EAvaColorStyle::Solid
2685     Выходит из ближайшего цикла или switch — break;
2687   Ветка EAvaShapeParametricMaterialStyle::LinearGradient
2688     Записывает в ActiveColor.ColorStyle значение EAvaColorStyle::LinearGradient
2689     Выходит из ближайшего цикла или switch — break;
2691   Ветка default
2692     Записывает в ActiveColor.ColorStyle значение EAvaColorStyle::None
2693     Выходит из ближайшего цикла или switch — break;
2696 Записывает в ActiveColor.PrimaryColor значение MeshData->ParametricMaterial.GetPrimaryColor()
2697 Записывает в ActiveColor.SecondaryColor значение MeshData->ParametricMaterial.GetSecondaryColor()
2698 Записывает в ActiveColor.bIsUnlit значение MeshData->ParametricMaterial.GetUseUnlitMaterial()
2700 Возвращает ActiveColor
```

<a id="sym-846790"></a>

## UAvaShapeDynamicMeshBase::MarkMeshRenderStateDirty

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeDynMeshBase.cpp, строка 2703 · function

```
void UAvaShapeDynamicMeshBase::MarkMeshRenderStateDirty() const
```

AST · строки 2703–2710

```
2705 Если (UDynamicMeshComponent* MeshComponent = GetShapeMeshComponent())
2707   Объявляет — UE::ActorModifierCore::FRenderStateDirtyReasonScope Scope(UE::ActorModifierCore::ERenderStateDirtyReason::Material);
2708   Вызывает MeshComponent->MarkRenderStateDirty()
```

<a id="sym-846791"></a>

## UAvaShapeEllipseDynamicMesh::SetNumSides

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeEllipseDynMesh.cpp, строка 8 · function

```
void UAvaShapeEllipseDynamicMesh::SetNumSides(uint8 InNumSides)
```

AST · строки 8–22

```
10 Если (NumSides == InNumSides)
12   Завершает вызов без значения
15 Если (InNumSides < UAvaShapeEllipseDynamicMesh::MinNumSides || InNumSides > UAvaShapeEllipseDynamicMesh::MaxNumSides)
17   Завершает вызов без значения
20 Записывает в NumSides значение InNumSides
21 Вызывает OnNumSidesChanged()
```

<a id="sym-846792"></a>

## UAvaShapeEllipseDynamicMesh::SetAngleDegree

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeEllipseDynMesh.cpp, строка 24 · function

```
void UAvaShapeEllipseDynamicMesh::SetAngleDegree(float InDegree)
```

AST · строки 24–38

```
26 Если (AngleDegree == InDegree)
28   Завершает вызов без значения
31 Если (InDegree < 0.f || InDegree > 360.f)
33   Завершает вызов без значения
36 Записывает в AngleDegree значение InDegree
37 Вызывает OnAngleDegreeChanged()
```

<a id="sym-846793"></a>

## UAvaShapeEllipseDynamicMesh::SetStartDegree

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeEllipseDynMesh.cpp, строка 40 · function

```
void UAvaShapeEllipseDynamicMesh::SetStartDegree(float InDegree)
```

AST · строки 40–54

```
42 Если (StartDegree == InDegree)
44   Завершает вызов без значения
47 Если (InDegree < 0.f || InDegree > 360.f)
49   Завершает вызов без значения
52 Записывает в StartDegree значение InDegree
53 Вызывает OnStartDegreeChanged()
```

<a id="sym-846794"></a>

## UAvaShapeEllipseDynamicMesh::PostEditChangeProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeEllipseDynMesh.cpp, строка 57 · function

```
void UAvaShapeEllipseDynamicMesh::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 57–80

```
59 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
61 Объявляет — static FName NumSidesName = GET_MEMBER_NAME_CHECKED(UAvaShapeEllipseDynamicMesh, NumSides);
63 Объявляет — static FName AngleDegreeName = GET_MEMBER_NAME_CHECKED(UAvaShapeEllipseDynamicMesh, AngleDegree);
64 Объявляет — static FName StartDegreeName = GET_MEMBER_NAME_CHECKED(UAvaShapeEllipseDynamicMesh, StartDegree);
66 Если (PropertyChangedEvent.MemberProperty->GetFName() == NumSidesName)
68   Вызывает OnNumSidesChanged()
71 Иначе
71   Если (PropertyChangedEvent.MemberProperty->GetFName() == AngleDegreeName)
73     Вызывает OnAngleDegreeChanged()
76   Иначе
76     Если (PropertyChangedEvent.MemberProperty->GetFName() == StartDegreeName)
78       Вызывает OnStartDegreeChanged()
```

<a id="sym-846795"></a>

## UAvaShapeEllipseDynamicMesh::OnNumSidesChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeEllipseDynMesh.cpp, строка 83 · function

```
void UAvaShapeEllipseDynamicMesh::OnNumSidesChanged()
```

AST · строки 83–87

```
85 Записывает в NumSides значение FMath::Clamp(NumSides, UAvaShapeEllipseDynamicMesh::MinNumSides, UAvaShapeEllipseDynamicMesh::MaxNumSides)
86 Вызывает MarkAllMeshesDirty()
```

<a id="sym-846796"></a>

## UAvaShapeEllipseDynamicMesh::OnAngleDegreeChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeEllipseDynMesh.cpp, строка 89 · function

```
void UAvaShapeEllipseDynamicMesh::OnAngleDegreeChanged()
```

Передаёт управление MarkAllMeshesDirty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 89–92

```
91 Вызывает MarkAllMeshesDirty()
```

<a id="sym-846797"></a>

## UAvaShapeEllipseDynamicMesh::OnStartDegreeChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeEllipseDynMesh.cpp, строка 94 · function

```
void UAvaShapeEllipseDynamicMesh::OnStartDegreeChanged()
```

Передаёт управление MarkAllMeshesDirty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 94–97

```
96 Вызывает MarkAllMeshesDirty()
```

<a id="sym-846798"></a>

## UAvaShapeEllipseDynamicMesh::IsMeshVisible

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeEllipseDynMesh.cpp, строка 99 · function

```
bool UAvaShapeEllipseDynamicMesh::IsMeshVisible(int32 MeshIndex)
```

AST · строки 99–108

```
101 Выбор ветви — switch (MeshIndex)
103   Ветка MESH_INDEX_PRIMARY
104     Возвращает AngleDegree > UE_KINDA_SMALL_NUMBER
105   Ветка default
106     Возвращает true
```

<a id="sym-846799"></a>

## UAvaShapeEllipseDynamicMesh::CreateMesh

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeEllipseDynMesh.cpp, строка 110 · function

```
bool UAvaShapeEllipseDynamicMesh::CreateMesh(FAvaShapeMesh & InMesh)
```

AST · строки 110–138

```
112 Если (InMesh.GetMeshIndex() == MESH_INDEX_PRIMARY)
114   Объявляет — const FVector2D OffsetBase = FVector2D(0.f, Size2D.Y / 2.f).GetRotated(StartDegree);
115   Объявляет — const FAvaShapeCachedVertex2D FirstVertex = CacheVertexCreate(InMesh, FVector2D(0, 0));
116   Объявляет — const float ScaleX = Size2D.X / Size2D.Y;
117   Объявляет — const float SideAngle = AngleDegree / NumSides;
119   Объявляет — FVector2D PreviousVertex = OffsetBase.GetRotated(SideAngle * 0);
120   Обновляет PreviousVertex.X операцией *= с ScaleX
121   Объявляет — int32 PreviousIndex = CacheVertex(InMesh, PreviousVertex, true);
123   Цикл — for (int32 SideIdx = 1; SideIdx <= NumSides; ++SideIdx)
125     Вызывает AddVertex(InMesh, FirstVertex)
126     Вызывает AddVertex(InMesh, PreviousIndex)
128     Объявляет — FVector2D NextVertex = OffsetBase.GetRotated(SideAngle * SideIdx);
129     Обновляет NextVertex.X операцией *= с ScaleX
130     Объявляет — int32 NextIndex = AddVertexRaw(InMesh, NextVertex, true);
132     Записывает в PreviousIndex значение NextIndex
137 Возвращает Super::CreateMesh(InMesh)
```

<a id="sym-846800"></a>

## UAvaShapeEllipseDynamicMesh::CanUpdateMeshInAnyThread

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeEllipseDynMesh.cpp, строка 140 · function

```
bool UAvaShapeEllipseDynamicMesh::CanUpdateMeshInAnyThread() const
```

AST · строки 140–143

```
142 Возвращает GetClass() == UAvaShapeEllipseDynamicMesh::StaticClass()
```

<a id="sym-846801"></a>

## UAvaShapeIrregularPolygonDynamicMesh::RecalculateExtent

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeIrregularPolygonDynMesh.cpp, строка 13 · function

```
void UAvaShapeIrregularPolygonDynamicMesh::RecalculateExtent()
```

AST · строки 13–38

```
15 Если (Points.Num() <= 1)
17   Записывает в Size2D значение FVector2D::ZeroVector
18   Записывает в Size3D.Y значение 0.f
19   Записывает в Size3D.Z значение 0.f
20   Завершает вызов без значения
23 Объявляет — FVector2D Min = Points[0].Location;
24 Объявляет — FVector2D Max = Points[0].Location;
26 Цикл — for (int32 PointIdx = 1; PointIdx < Points.Num(); ++PointIdx)
28   Записывает в Min.X значение FMath::Min(Min.X, Points[PointIdx].Location.X)
29   Записывает в Max.X значение FMath::Max(Max.X, Points[PointIdx].Location.X)
30   Записывает в Min.Y значение FMath::Min(Min.Y, Points[PointIdx].Location.Y)
31   Записывает в Max.Y значение FMath::Max(Max.Y, Points[PointIdx].Location.Y)
34 Записывает в Size2D.X значение Max.X - Min.X
35 Записывает в Size2D.Y значение Max.Y - Min.Y
36 Записывает в Size3D.Y значение Size2D.X
37 Записывает в Size3D.Z значение Size2D.Y
```

<a id="sym-846802"></a>

## UAvaShapeIrregularPolygonDynamicMesh::RecalculateActorPosition

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeIrregularPolygonDynMesh.cpp, строка 40 · function

```
void UAvaShapeIrregularPolygonDynamicMesh::RecalculateActorPosition()
```

AST · строки 40–70

```
42 Объявляет — FVector2D Min = Points[0].Location;
43 Объявляет — FVector2D Max = Points[0].Location;
45 Цикл — for (int32 PointIdx = 1; PointIdx < Points.Num(); ++PointIdx)
47   Записывает в Min.X значение FMath::Min(Min.X, Points[PointIdx].Location.X)
48   Записывает в Max.X значение FMath::Max(Max.X, Points[PointIdx].Location.X)
49   Записывает в Min.Y значение FMath::Min(Min.Y, Points[PointIdx].Location.Y)
50   Записывает в Max.Y значение FMath::Max(Max.Y, Points[PointIdx].Location.Y)
53 Объявляет — FVector2D Center = (Max + Min) / 2.f;
55 Если (GetShapeMeshComponent() && (Center.X != 0.f || Center.Y != 0.f))
57   Перебор — for (FAvaShapeRoundedCorner& Point : Points)
58     Обновляет Point.Location операцией -= с Center
60   Объявляет — FVector ActorMove = FVector::ZeroVector;
61   Записывает в ActorMove.Y значение Center.X
62   Записывает в ActorMove.Z значение Center.Y
64   Объявляет — FTransform MeshTransform = GetTransform();
65   Записывает в ActorMove значение MeshTransform.TransformVector(ActorMove)
66   Вызывает SetMeshRegenWorldLocation(MeshTransform.GetLocation() + ActorMove, false)
68   Вызывает MarkAllMeshesDirty()
```

<a id="sym-846803"></a>

## UAvaShapeIrregularPolygonDynamicMesh::CanAddPoint

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeIrregularPolygonDynMesh.cpp, строка 72 · function

```
bool UAvaShapeIrregularPolygonDynamicMesh::CanAddPoint(const FVector2D & InPoint)
```

AST · строки 72–118

```
74 Если (Points.Num() > 0)
81   Если (IsPointTooCloseToAnotherPoint(InPoint, false))
83     Возвращает false
86   Если (Points.Num() > 1)
93     Если (IsPointTooCloseToALine(InPoint))
95       Возвращает false
98     Если (IsLineTooCloseToAPoint(Points.Last().Location, InPoint))
100       Возвращает false
103     Если (Points.Num() > 2)
109       Если (DoesLineIntersectBorder(Points.Last().Location, InPoint))
111         Возвращает false
117 Возвращает true
```

<a id="sym-846804"></a>

## UAvaShapeIrregularPolygonDynamicMesh::DoLinesIntersect

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeIrregularPolygonDynMesh.cpp, строка 120 · function

```
bool UAvaShapeIrregularPolygonDynamicMesh::DoLinesIntersect(const FVector2D Origin1,const FVector2D End1,const FVector2D Origin2,const FVector2D End2)
```

AST · строки 120–143

```
123 Объявляет — FVector2D Vector1 = End1 - Origin1;
124 Объявляет — FVector2D Vector2 = End2 - Origin2;
126 Объявляет — float Determinant = (-Vector2.X * Vector1.Y + Vector1.X * Vector2.Y);
128 Если (Determinant == 0)
130   Возвращает false
133 Объявляет — float Mu = (-Vector1.Y * (Origin1.X - Origin2.X) + Vector1.X * (Origin1.Y - Origin2.Y)) / Determinant;
135 Если (Mu < 0 || Mu > 1)
137   Возвращает false
140 Записывает в Mu значение (Vector2.X * (Origin1.Y - Origin2.Y) - Vector2.Y * (Origin1.X - Origin2.X)) / Determinant
142 Возвращает (Mu >= 0.f && Mu <= 1.f)
```

<a id="sym-846805"></a>

## UAvaShapeIrregularPolygonDynamicMesh::DoesLineIntersectBorder

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeIrregularPolygonDynMesh.cpp, строка 145 · function

```
bool UAvaShapeIrregularPolygonDynamicMesh::DoesLineIntersectBorder(const FVector2D CheckOrigin,const FVector2D CheckEnd) const
```

AST · строки 145–166

```
148 Цикл — for (int32 PointIdx = 1; PointIdx < Points.Num(); ++PointIdx)
150   Объявляет — FVector2D Origin = Points[PointIdx - 1].Location;
151   Объявляет — FVector2D End = Points[PointIdx].Location;
154   Если (CheckOrigin == Origin || CheckOrigin == End || CheckEnd == Origin || CheckEnd == End)
156     Переходит к следующей итерации — continue;
159   Если (DoLinesIntersect(CheckOrigin, CheckEnd, Origin, End))
161     Возвращает true
165 Возвращает false
```

<a id="sym-846806"></a>

## UAvaShapeIrregularPolygonDynamicMesh::IsPointTooCloseToAnotherPoint

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeIrregularPolygonDynMesh.cpp, строка 168 · function

```
bool UAvaShapeIrregularPolygonDynamicMesh::IsPointTooCloseToAnotherPoint(const FVector2D & InPoint,bool bAllowExactlyOneMatch) const
```

AST · строки 168–199

```
171 Объявляет — bool bHasMatch = false;
174 Перебор — for (const FAvaShapeRoundedCorner& Point : Points)
176   Если (InPoint == Point.Location)
178     Если (!bAllowExactlyOneMatch)
180       Возвращает true
183     Если (bHasMatch)
185       Возвращает true
188     Записывает в bHasMatch значение true
189     Переходит к следующей итерации — continue;
192   Если ((Point.Location - InPoint).SizeSquared() < UAvaShapeIrregularPolygonDynamicMesh::MinPointDistance)
194     Возвращает true
198 Возвращает false
```

<a id="sym-846807"></a>

## UAvaShapeIrregularPolygonDynamicMesh::IsPointTooCloseToALine

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeIrregularPolygonDynMesh.cpp, строка 201 · function

```
bool UAvaShapeIrregularPolygonDynamicMesh::IsPointTooCloseToALine(const FVector2D & InPoint) const
```

AST · строки 201–226

```
204 Цикл — for (int32 PointIdx = 0; PointIdx < Points.Num(); ++PointIdx)
206   Объявляет — int32 PreviousPointIdx = (PointIdx > 0 ? PointIdx - 1 : Points.Num() - 1);
208   Если (InPoint == Points[PreviousPointIdx].Location || InPoint == Points[PointIdx].Location)
210     Переходит к следующей итерации — continue;
213   Объявляет — FVector2D ClosestPoint = UE::AvaShapes::FindClosestPointOnLine( Points[PreviousPointIdx].Location, Points[PointIdx].Location, InPoint );
219   Если ((InPoint - ClosestPoint).Size() < UAvaShapeIrregularPolygonDynamicMesh::MinPointDistance)
221     Возвращает true
225 Возвращает false
```

<a id="sym-846808"></a>

## UAvaShapeIrregularPolygonDynamicMesh::IsLineTooCloseToAPoint

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeIrregularPolygonDynMesh.cpp, строка 228 · function

```
bool UAvaShapeIrregularPolygonDynamicMesh::IsLineTooCloseToAPoint(const FVector2D & Start,const FVector2D & End) const
```

AST · строки 228–246

```
230 Цикл — for (int32 PointIdx = 0; PointIdx < Points.Num(); ++PointIdx)
232   Если (Points[PointIdx].Location == Start || Points[PointIdx].Location == End)
234     Переходит к следующей итерации — continue;
237   Объявляет — FVector2D ClosestPoint = UE::AvaShapes::FindClosestPointOnLine(Start, End, Points[PointIdx].Location);
239   Если ((ClosestPoint - Points[PointIdx].Location).Size() < UAvaShapeIrregularPolygonDynamicMesh::MinPointDistance)
241     Возвращает true
245 Возвращает false
```

<a id="sym-846809"></a>

## UAvaShapeIrregularPolygonDynamicMesh::CanBeGenerated

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeIrregularPolygonDynMesh.cpp, строка 248 · function

```
bool UAvaShapeIrregularPolygonDynamicMesh::CanBeGenerated() const
```

AST · строки 248–256

```
250 Если (Points.Num() < 3)
252   Возвращает false
255 Возвращает !DoesLineIntersectBorder(Points[0].Location, Points.Last().Location)
```

<a id="sym-846810"></a>

## UAvaShapeIrregularPolygonDynamicMesh::AddPoint

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeIrregularPolygonDynMesh.cpp, строка 258 · function

```
bool UAvaShapeIrregularPolygonDynamicMesh::AddPoint(const FVector2D & InPoint)
```

AST · строки 258–276

```
260 Если (!CanAddPoint(InPoint))
262   Возвращает false
265 Вызывает Points.Add(InPoint)
266 Вызывает PreEditPoints.Add(FVector2D::ZeroVector)
268 Объявляет — FAvaShapeRoundedCornerSettings Settings;
269 Записывает в Settings.BevelSize значение GlobalBevelSize
270 Записывает в Settings.BevelSubdivisions значение GlobalBevelSubdivisions
271 Записывает в Points.Last().Settings значение Settings
273 Вызывает OnPointsUpdated()
275 Возвращает true
```

<a id="sym-846811"></a>

## UAvaShapeIrregularPolygonDynamicMesh::RemovePoint

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeIrregularPolygonDynMesh.cpp, строка 278 · function

```
bool UAvaShapeIrregularPolygonDynamicMesh::RemovePoint(int32 PointIdx)
```

AST · строки 278–302

```
280 Если (!Points.IsValidIndex(PointIdx))
282   Возвращает false
286 Если (Points.Num() > 3 && PointIdx > 0 && PointIdx < (Points.Num() - 1))
288   Объявляет — FVector2D PreviousPoint = Points[PointIdx > 0 ? PointIdx - 1 : Points.Num() - 1].Location;
289   Объявляет — FVector2D NextPoint = Points[PointIdx < (Points.Num() - 1) ? PointIdx + 1 : 0].Location;
291   Если (DoesLineIntersectBorder(PreviousPoint, NextPoint))
293     Возвращает false
297 Вызывает Points.RemoveAt(PointIdx)
298 Вызывает PreEditPoints.RemoveAt(PointIdx)
299 Вызывает OnPointsUpdated()
301 Возвращает true
```

<a id="sym-846812"></a>

## UAvaShapeIrregularPolygonDynamicMesh::RemoveFirstPoint

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeIrregularPolygonDynMesh.cpp, строка 304 · function

```
bool UAvaShapeIrregularPolygonDynamicMesh::RemoveFirstPoint()
```

Возвращает результат RemovePoint с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 304–307

```
306 Возвращает RemovePoint(0)
```

<a id="sym-846813"></a>

## UAvaShapeIrregularPolygonDynamicMesh::RemoveLastPoint

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeIrregularPolygonDynMesh.cpp, строка 309 · function

```
bool UAvaShapeIrregularPolygonDynamicMesh::RemoveLastPoint()
```

AST · строки 309–312

```
311 Возвращает RemovePoint(Points.Num() - 1)
```

<a id="sym-846814"></a>

## UAvaShapeIrregularPolygonDynamicMesh::RemoveAllPoints

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeIrregularPolygonDynMesh.cpp, строка 314 · function

```
bool UAvaShapeIrregularPolygonDynamicMesh::RemoveAllPoints()
```

AST · строки 314–326

```
316 Если (Points.Num() == 0)
318   Возвращает true
321 Вызывает Points.SetNum(0)
322 Вызывает PreEditPoints.SetNum(0)
323 Вызывает OnPointsUpdated()
325 Возвращает true
```

<a id="sym-846815"></a>

## UAvaShapeIrregularPolygonDynamicMesh::BackupPoints

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeIrregularPolygonDynMesh.cpp, строка 328 · function

```
void UAvaShapeIrregularPolygonDynamicMesh::BackupPoints()
```

AST · строки 328–332

```
330 Вызывает PreEditPoints.Empty()
331 Вызывает PreEditPoints.Append(Points)
```

<a id="sym-846816"></a>

## UAvaShapeIrregularPolygonDynamicMesh::RestorePoints

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeIrregularPolygonDynMesh.cpp, строка 334 · function

```
void UAvaShapeIrregularPolygonDynamicMesh::RestorePoints()
```

AST · строки 334–338

```
336 Вызывает Points.Empty()
337 Вызывает Points.Append(PreEditPoints)
```

<a id="sym-846817"></a>

## UAvaShapeIrregularPolygonDynamicMesh::SetPoints

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeIrregularPolygonDynMesh.cpp, строка 340 · function

```
void UAvaShapeIrregularPolygonDynamicMesh::SetPoints(const TArray<FVector2D> & InPoints)
```

AST · строки 340–347

```
342 Вызывает BackupPoints()
343 Вызывает Points.Empty()
344 Вызывает Points.Append(InPoints)
346 Вызывает CheckNewPointsArray()
```

<a id="sym-846818"></a>

## UAvaShapeIrregularPolygonDynamicMesh::SetPoints

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeIrregularPolygonDynMesh.cpp, строка 349 · function

```
void UAvaShapeIrregularPolygonDynamicMesh::SetPoints(const TArray<FAvaShapeRoundedCorner> & InPoints)
```

AST · строки 349–356

```
351 Вызывает BackupPoints()
352 Вызывает Points.Empty()
353 Вызывает Points.Append(InPoints)
355 Вызывает CheckNewPointsArray()
```

<a id="sym-846819"></a>

## UAvaShapeIrregularPolygonDynamicMesh::SetLocation

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeIrregularPolygonDynMesh.cpp, строка 358 · function

```
bool UAvaShapeIrregularPolygonDynamicMesh::SetLocation(int32 PointIdx,const FVector2D & InPoint)
```

AST · строки 358–388

```
360 Если (!Points.IsValidIndex(PointIdx))
362   Возвращает false
365 Если (Points[PointIdx].Location == InPoint)
367   Возвращает false
370 Записывает в PreEditPoints[PointIdx] значение Points[PointIdx]
371 Записывает в Points[PointIdx].Location значение InPoint
374 Объявляет — const float BevelSizeCached = Points[PointIdx].Settings.BevelSize;
375 Если (Points[PointIdx].Settings.BevelSize == 0)
377   Вызывает SetBevelSize(PointIdx, 0.01f)
379 Иначе
381   Вызывает SetBevelSize(PointIdx, 0.0f)
383 Вызывает SetBevelSize(PointIdx, BevelSizeCached)
385 Вызывает OnLocationUpdated(PointIdx)
387 Возвращает true
```

<a id="sym-846820"></a>

## UAvaShapeIrregularPolygonDynamicMesh::GetMaxBevelSizeForPoint

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeIrregularPolygonDynMesh.cpp, строка 390 · function

```
float UAvaShapeIrregularPolygonDynamicMesh::GetMaxBevelSizeForPoint(int32 PointIdx) const
```

AST · строки 390–429

```
392 Если (!Points.IsValidIndex(PointIdx))
394   Возвращает 0.f
398 Если (Points.Num() < 2)
400   Возвращает 0.f
403 Объявляет — int32 PreviousIdx = (PointIdx > 0 ? PointIdx - 1 : Points.Num() - 1);
404 Объявляет — int32 NextIdx = (PointIdx < (Points.Num() - 1) ? PointIdx + 1 : 0);
406 Объявляет — float MinDistance = FMath::Min((Points[PreviousIdx].Location - Points[PointIdx].Location).Size(), (Points[NextIdx].Location - Points[PointIdx].Location).Size()) / 2.1f;
409 Цикл — for (int32 PointCompareIdx = 0; PointCompareIdx < Points.Num(); ++PointCompareIdx)
411   Если (PointCompareIdx == PointIdx || PointCompareIdx == PreviousIdx || PointCompareIdx == NextIdx)
413     Переходит к следующей итерации — continue;
416   Объявляет — float CurrentDistance = (Points[PointCompareIdx].Location - Points[PointIdx].Location).Size() / 1.1f;
418   Если (MinDistance < 0.f)
420     Записывает в MinDistance значение CurrentDistance
422   Иначе
424     Записывает в MinDistance значение FMath::Min(MinDistance, CurrentDistance)
428 Возвращает MinDistance
```

<a id="sym-846821"></a>

## UAvaShapeIrregularPolygonDynamicMesh::BreakSide

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeIrregularPolygonDynMesh.cpp, строка 431 · function

```
bool UAvaShapeIrregularPolygonDynamicMesh::BreakSide(int32 InPointIdx)
```

AST · строки 431–466

```
433 Если (!Points.IsValidIndex(InPointIdx))
435   Возвращает false
438 Если (Points.Num() < 2)
440   Возвращает false
443 Объявляет — const int32 NextPointIdx = InPointIdx == (Points.Num() - 1) ? 0 : InPointIdx + 1;
445 Объявляет — FAvaShapeRoundedCorner NewPoint;
446 Записывает в NewPoint.Location значение (Points[InPointIdx].Location * 0.5) + (Points[NextPointIdx].Location * 0.5)
447 Записывает в NewPoint.Settings.BevelSize значение (Points[InPointIdx].Settings.BevelSize * 0.5) + (Points[NextPointIdx].Settings.BevelSize * 0.5)
448 Записывает в NewPoint.Settings.BevelSubdivisions значение (Points[InPointIdx].Settings.BevelSubdivisions * 0.5) + (Points[NextPointIdx].Settings.BevelSubdivisions * 0.5)
450 Объявляет — const float AdjustmentToBreakStraightLine = FMath::Clamp((Points[InPointIdx].Location - Points[NextPointIdx].Location).Size() / 10.f, 1.f, 5.f);
451 Обновляет NewPoint.Location операцией += с NewPoint.Location.GetSafeNormal() * AdjustmentToBreakStraightLine
453 Вызывает BackupPoints()
456 Если (NextPointIdx == 0)
458   Вызывает Points.Add(NewPoint)
460 Иначе
462   Вызывает Points.Insert(NewPoint, InPointIdx + 1)
465 Возвращает CheckNewPointsArray()
```

<a id="sym-846822"></a>

## UAvaShapeIrregularPolygonDynamicMesh::SetBevelSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeIrregularPolygonDynMesh.cpp, строка 468 · function

```
bool UAvaShapeIrregularPolygonDynamicMesh::SetBevelSize(int32 PointIdx,float InBevelSize)
```

AST · строки 468–489

```
470 Если (!Points.IsValidIndex(PointIdx))
472   Возвращает false
475 Если (Points[PointIdx].Settings.BevelSize == InBevelSize)
477   Возвращает false
480 Если (InBevelSize < 0 || InBevelSize > 1)
482   Возвращает false
485 Записывает в Points[PointIdx].Settings.BevelSize значение InBevelSize
486 Вызывает OnBevelSizeChanged(PointIdx)
488 Возвращает true
```

<a id="sym-846823"></a>

## UAvaShapeIrregularPolygonDynamicMesh::SetBevelSubdivisions

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeIrregularPolygonDynMesh.cpp, строка 491 · function

```
bool UAvaShapeIrregularPolygonDynamicMesh::SetBevelSubdivisions(int32 PointIdx,uint8 InBevelSubdivisions)
```

AST · строки 491–512

```
493 Если (!Points.IsValidIndex(PointIdx))
495   Возвращает false
498 Если (Points[PointIdx].Settings.BevelSubdivisions == InBevelSubdivisions)
500   Возвращает false
503 Если (InBevelSubdivisions > UAvaShapeDynamicMeshBase::MaxSubdivisions)
505   Возвращает false
508 Записывает в Points[PointIdx].Settings.BevelSubdivisions значение InBevelSubdivisions
509 Вызывает OnBevelSubdivisionsChanged(PointIdx)
511 Возвращает true
```

<a id="sym-846824"></a>

## UAvaShapeIrregularPolygonDynamicMesh::ShiftPoints

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeIrregularPolygonDynMesh.cpp, строка 514 · function

```
bool UAvaShapeIrregularPolygonDynamicMesh::ShiftPoints(const FVector2D & Amount)
```

AST · строки 514–524

```
516 Перебор — for (FAvaShapeRoundedCorner& Point : Points)
518   Обновляет Point.Location операцией += с Amount
521 Вызывает MarkAllMeshesDirty()
523 Возвращает true
```

<a id="sym-846825"></a>

## UAvaShapeIrregularPolygonDynamicMesh::SetGlobalBevelSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeIrregularPolygonDynMesh.cpp, строка 526 · function

```
void UAvaShapeIrregularPolygonDynamicMesh::SetGlobalBevelSize(float InBevelSize)
```

AST · строки 526–535

```
528 Если (InBevelSize < 0 || InBevelSize > 1)
530   Завершает вызов без значения
533 Записывает в GlobalBevelSize значение InBevelSize
534 Вызывает OnGlobalBevelSizeChanged()
```

<a id="sym-846826"></a>

## UAvaShapeIrregularPolygonDynamicMesh::SetGlobalBevelSubdivisions

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeIrregularPolygonDynMesh.cpp, строка 537 · function

```
void UAvaShapeIrregularPolygonDynamicMesh::SetGlobalBevelSubdivisions(uint8 InBevelSubdivisions)
```

AST · строки 537–546

```
539 Если (InBevelSubdivisions > UAvaShapeDynamicMeshBase::MaxSubdivisions)
541   Завершает вызов без значения
544 Записывает в GlobalBevelSubdivisions значение InBevelSubdivisions
545 Вызывает OnGlobalBevelSubdivisionsChanged()
```

<a id="sym-846827"></a>

## UAvaShapeIrregularPolygonDynamicMesh::PreEditChange

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeIrregularPolygonDynMesh.cpp, строка 549 · function

```
void UAvaShapeIrregularPolygonDynamicMesh::PreEditChange(FProperty * PropertyAboutToChange)
```

AST · строки 549–576

```
551 Вызывает Super::PreEditChange(PropertyAboutToChange)
553 Если (!PropertyAboutToChange)
555   Завершает вызов без значения
558 Объявляет — const FName PropertyName = PropertyAboutToChange->GetFName();
560 Объявляет — static const FName PointsName = GET_MEMBER_NAME_CHECKED(UAvaShapeIrregularPolygonDynamicMesh, Points);
561 Объявляет — static const FName LocationName = GET_MEMBER_NAME_CHECKED(FAvaShapeRoundedCorner, Location);
562 Объявляет — static const FName BevelSizeName = GET_MEMBER_NAME_CHECKED(FAvaShapeRoundedCornerSettings, BevelSize);
563 Объявляет — static const FName BevelSubdivisionsName = GET_MEMBER_NAME_CHECKED(FAvaShapeRoundedCornerSettings, BevelSubdivisions);
564 Объявляет — static const FName XName = FName("X");
565 Объявляет — static const FName YName = FName("Y");
567 Если (PropertyName == PointsName || PropertyName == LocationName || PropertyName == BevelSizeName || PropertyName == BevelSubdivisionsName || PropertyName == XName || PropertyName == YName)
574   Вызывает BackupPoints()
```

<a id="sym-846828"></a>

## UAvaShapeIrregularPolygonDynamicMesh::PostEditChangeProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeIrregularPolygonDynMesh.cpp, строка 578 · function

```
void UAvaShapeIrregularPolygonDynamicMesh::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 578–623

```
580 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
582 Объявляет — const FName MemberName = PropertyChangedEvent.GetMemberPropertyName();
583 Объявляет — const FName PropertyName = PropertyChangedEvent.GetPropertyName();
585 Объявляет — static FName PointsName = GET_MEMBER_NAME_CHECKED(UAvaShapeIrregularPolygonDynamicMesh, Points);
586 Объявляет — static FName LocationName = GET_MEMBER_NAME_CHECKED(FAvaShapeRoundedCorner, Location);
587 Объявляет — static FName BevelSizeName = GET_MEMBER_NAME_CHECKED(FAvaShapeRoundedCornerSettings, BevelSize);
588 Объявляет — static FName BevelSubdivisionsName = GET_MEMBER_NAME_CHECKED(FAvaShapeRoundedCornerSettings, BevelSubdivisions);
589 Объявляет — static FName GlobalBevelSubdivisionsName = GET_MEMBER_NAME_CHECKED(UAvaShapeIrregularPolygonDynamicMesh, GlobalBevelSubdivisions);
590 Объявляет — static FName GlobalBevelSizeName = GET_MEMBER_NAME_CHECKED(UAvaShapeIrregularPolygonDynamicMesh, GlobalBevelSize);
591 Объявляет — static FName XName = FName("X");
592 Объявляет — static FName YName = FName("Y");
594 Если (MemberName == PointsName)
596   Если (PropertyName == LocationName || PropertyName == XName || PropertyName == YName)
600     Вызывает OnLocationsUpdated()
602   Иначе
602     Если (PropertyName == BevelSizeName)
604       Вызывает OnBevelSizeChanged()
606     Иначе
606       Если (PropertyName == BevelSubdivisionsName)
608         Вызывает OnBevelSubdivisionsChanged()
610       Иначе
612         Вызывает OnPointsUpdated()
615 Иначе
615   Если (MemberName == GlobalBevelSubdivisionsName)
617     Вызывает OnGlobalBevelSubdivisionsChanged()
619   Иначе
619     Если (MemberName == GlobalBevelSizeName)
621       Вызывает OnGlobalBevelSizeChanged()
```

<a id="sym-846829"></a>

## UAvaShapeIrregularPolygonDynamicMesh::CheckNewPointsArray

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeIrregularPolygonDynMesh.cpp, строка 626 · function

```
bool UAvaShapeIrregularPolygonDynamicMesh::CheckNewPointsArray()
```

AST · строки 626–655

```
628 Если (Points.Num() < 4)
630   Вызывает OnPointsUpdated()
631   Возвращает true
635 Объявляет — TArray<FAvaShapeRoundedCorner> TempPoints;
636 Вызывает TempPoints.Append(Points)
637 Вызывает Points.Empty()
639 Цикл — for (int32 PointIdx = 0; PointIdx < TempPoints.Num(); ++PointIdx)
641   Если (AddPoint(TempPoints[PointIdx].Location))
643     Записывает в Points[PointIdx].Settings значение TempPoints[PointIdx].Settings
644     Записывает в Points[PointIdx].CornerMetrics значение TempPoints[PointIdx].CornerMetrics
645     Переходит к следующей итерации — continue;
648   Вызывает RestorePoints()
649   Возвращает false
652 Вызывает RecalculateExtent()
654 Возвращает true
```

<a id="sym-846830"></a>

## UAvaShapeIrregularPolygonDynamicMesh::OnPointsUpdated

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeIrregularPolygonDynMesh.cpp, строка 657 · function

```
void UAvaShapeIrregularPolygonDynamicMesh::OnPointsUpdated()
```

AST · строки 657–665

```
659 Вызывает RecalculateExtent()
661 Если (CanBeGenerated())
663   Вызывает MarkAllMeshesDirty()
```

<a id="sym-846831"></a>

## UAvaShapeIrregularPolygonDynamicMesh::OnLocationsUpdated

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeIrregularPolygonDynMesh.cpp, строка 667 · function

```
void UAvaShapeIrregularPolygonDynamicMesh::OnLocationsUpdated()
```

AST · строки 667–676

```
669 Цикл — for (int32 PointIdx = 0; PointIdx < Points.Num(); ++PointIdx)
671   Если (Points[PointIdx].Location != PreEditPoints[PointIdx].Location)
673     Вызывает OnLocationUpdated(PointIdx)
```

<a id="sym-846832"></a>

## UAvaShapeIrregularPolygonDynamicMesh::OnLocationUpdated

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeIrregularPolygonDynMesh.cpp, строка 678 · function

```
void UAvaShapeIrregularPolygonDynamicMesh::OnLocationUpdated(int32 InPointIdx)
```

AST · строки 678–765

```
680 Если (!Points.IsValidIndex(InPointIdx))
682   Завершает вызов без значения
685 Объявляет — int32 PreviousPointIdx = (InPointIdx > 0 ? InPointIdx - 1 : Points.Num() - 1);
686 Объявляет — int32 NextPointIdx = (InPointIdx < (Points.Num() - 1) ? InPointIdx + 1 : 0);
688 Если (Points.Num() > 0)
695   Если (IsPointTooCloseToAnotherPoint(Points[InPointIdx].Location, true))
697     Записывает в Points[InPointIdx].Location значение PreEditPoints[InPointIdx].Location
698     Завершает вызов без значения
702   Если (Points.Num() > 2)
709     Если (IsPointTooCloseToALine(Points[InPointIdx].Location))
711       Записывает в Points[InPointIdx].Location значение PreEditPoints[InPointIdx].Location
712       Завершает вызов без значения
715     Если (IsLineTooCloseToAPoint(Points[PreviousPointIdx].Location, Points[InPointIdx].Location))
717       Записывает в Points[InPointIdx] значение PreEditPoints[InPointIdx]
718       Завершает вызов без значения
721     Если (IsLineTooCloseToAPoint(Points[InPointIdx].Location, Points[NextPointIdx].Location))
723       Записывает в Points[InPointIdx] значение PreEditPoints[InPointIdx]
724       Завершает вызов без значения
728     Если (Points.Num() > 3)
734       Объявляет — bool bIsEnd = (InPointIdx == 0 || InPointIdx == (Points.Num() - 1));
738       Если (!bIsEnd)
740         Объявляет — FVector2D PreviousPoint = Points[InPointIdx > 0 ? InPointIdx - 1 : Points.Num() - 1].Location;
741         Объявляет — FVector2D NextPoint = Points[InPointIdx < (Points.Num() - 1) ? InPointIdx + 1 : 0].Location;
743         Если (DoesLineIntersectBorder(PreviousPoint, Points[InPointIdx].Location) || DoesLineIntersectBorder(Points[InPointIdx].Location, NextPoint))
746           Записывает в Points[InPointIdx] значение PreEditPoints[InPointIdx]
747           Завершает вызов без значения
753     Записывает в Points[PreviousPointIdx].CornerMetrics.bValid значение false
754     Записывает в Points[InPointIdx].CornerMetrics.bValid значение false
755     Записывает в Points[NextPointIdx].CornerMetrics.bValid значение false
759 Вызывает RecalculateExtent()
761 Если (CanBeGenerated())
763   Вызывает MarkAllMeshesDirty()
```

<a id="sym-846833"></a>

## UAvaShapeIrregularPolygonDynamicMesh::OnBevelSizeChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeIrregularPolygonDynMesh.cpp, строка 767 · function

```
void UAvaShapeIrregularPolygonDynamicMesh::OnBevelSizeChanged()
```

AST · строки 767–776

```
769 Цикл — for (int32 PointIdx = 0; PointIdx < Points.Num(); ++PointIdx)
771   Если (Points[PointIdx].Settings.BevelSize != PreEditPoints[PointIdx].Settings.BevelSize)
773     Вызывает OnBevelSizeChanged(PointIdx)
```

<a id="sym-846834"></a>

## UAvaShapeIrregularPolygonDynamicMesh::OnBevelSizeChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeIrregularPolygonDynMesh.cpp, строка 778 · function

```
void UAvaShapeIrregularPolygonDynamicMesh::OnBevelSizeChanged(int32 PointIdx)
```

AST · строки 778–796

```
780 Если (!Points.IsValidIndex(PointIdx))
782   Завершает вызов без значения
785 Если (Points[PointIdx].Settings.BevelSize > 0 && Points[PointIdx].Settings.BevelSubdivisions == 0)
787   Вызывает SetBevelSubdivisions(PointIdx, UAvaShapeDynamicMeshBase::DefaultSubdivisions)
790 Записывает в Points[PointIdx].CornerMetrics.bValid значение false
792 Если (CanBeGenerated())
794   Вызывает MarkAllMeshesDirty()
```

<a id="sym-846835"></a>

## UAvaShapeIrregularPolygonDynamicMesh::OnBevelSubdivisionsChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeIrregularPolygonDynMesh.cpp, строка 798 · function

```
void UAvaShapeIrregularPolygonDynamicMesh::OnBevelSubdivisionsChanged()
```

AST · строки 798–807

```
800 Цикл — for (int32 PointIdx = 0; PointIdx < Points.Num(); ++PointIdx)
802   Если (Points[PointIdx].Settings.BevelSubdivisions != PreEditPoints[PointIdx].Settings.BevelSubdivisions)
804     Вызывает OnBevelSubdivisionsChanged(PointIdx)
```

<a id="sym-846836"></a>

## UAvaShapeIrregularPolygonDynamicMesh::OnBevelSubdivisionsChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeIrregularPolygonDynMesh.cpp, строка 809 · function

```
void UAvaShapeIrregularPolygonDynamicMesh::OnBevelSubdivisionsChanged(int32 PointIdx)
```

AST · строки 809–827

```
811 Если (!Points.IsValidIndex(PointIdx))
813   Завершает вызов без значения
816 Если (Points[PointIdx].Settings.BevelSubdivisions > 0 && Points[PointIdx].Settings.BevelSize == 0.f)
818   Вызывает SetBevelSize(PointIdx, 0.25f)
821 Записывает в Points[PointIdx].CornerMetrics.bValid значение false
823 Если (CanBeGenerated())
825   Вызывает MarkAllMeshesDirty()
```

<a id="sym-846837"></a>

## UAvaShapeIrregularPolygonDynamicMesh::OnGlobalBevelSubdivisionsChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeIrregularPolygonDynMesh.cpp, строка 829 · function

```
void UAvaShapeIrregularPolygonDynamicMesh::OnGlobalBevelSubdivisionsChanged()
```

AST · строки 829–835

```
831 Цикл — for (int32 PointIdx = 0; PointIdx < Points.Num(); ++PointIdx)
833   Вызывает SetBevelSubdivisions(PointIdx, GlobalBevelSubdivisions)
```

<a id="sym-846838"></a>

## UAvaShapeIrregularPolygonDynamicMesh::OnGlobalBevelSizeChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeIrregularPolygonDynMesh.cpp, строка 837 · function

```
void UAvaShapeIrregularPolygonDynamicMesh::OnGlobalBevelSizeChanged()
```

AST · строки 837–843

```
839 Цикл — for (int32 PointIdx = 0; PointIdx < Points.Num(); ++PointIdx)
841   Вызывает SetBevelSize(PointIdx, GlobalBevelSize)
```

<a id="sym-846839"></a>

## UAvaShapeIrregularPolygonDynamicMesh::ScreenToWorld

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeIrregularPolygonDynMesh.cpp, строка 845 · function

```
FVector UAvaShapeIrregularPolygonDynamicMesh::ScreenToWorld(const FVector2D & ScreenLocation) const
```

AST · строки 845–852

```
847 Объявляет — FTransform ActorTransform = GetTransform();
848 Объявляет — FVector WorldLocation = FVector(0.f, ScreenLocation.X, ScreenLocation.Y);
849 Записывает в WorldLocation значение ActorTransform.TransformPosition(WorldLocation)
851 Возвращает WorldLocation
```

<a id="sym-846840"></a>

## UAvaShapeIrregularPolygonDynamicMesh::IsLocationInsideShape

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeIrregularPolygonDynMesh.cpp, строка 854 · function

```
bool UAvaShapeIrregularPolygonDynamicMesh::IsLocationInsideShape(const FVector2D & Location)
```

AST · строки 854–872

```
857 Объявляет — FVector2D Start = Location - 9999.f;
858 Объявляет — int32 EdgeCrosses = 0;
860 Цикл — for (int32 PointIdx = 0; PointIdx < Points.Num(); ++PointIdx)
862   Объявляет — FVector2D EdgeStart = Points[PointIdx == 0 ? Points.Num() - 1 : PointIdx - 1].Location;
863   Объявляет — FVector2D EdgeEnd = Points[PointIdx].Location;
865   Если (UAvaShapeIrregularPolygonDynamicMesh::DoLinesIntersect(Start, Location, EdgeStart, EdgeEnd))
867     Операция — ++EdgeCrosses
871 Возвращает ((EdgeCrosses % 2) == 1)
```

<a id="sym-846841"></a>

## UAvaShapeIrregularPolygonDynamicMesh::ClearMesh

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeIrregularPolygonDynMesh.cpp, строка 874 · function

```
bool UAvaShapeIrregularPolygonDynamicMesh::ClearMesh()
```

AST · строки 874–889

```
876 Если (!Super::ClearMesh())
878   Возвращает false
881 Перебор — for (FAvaShapeRoundedCorner& Point : Points)
883   Вызывает Point.CornerMetrics.End.ClearIndex()
884   Вызывает Point.CornerMetrics.Start.ClearIndex()
885   Вызывает Point.CornerMetrics.VertexAnchor.ClearIndex()
888 Возвращает true
```

<a id="sym-846842"></a>

## UAvaShapeIrregularPolygonDynamicMesh::CreateMesh

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeIrregularPolygonDynMesh.cpp, строка 891 · function

```
bool UAvaShapeIrregularPolygonDynamicMesh::CreateMesh(FAvaShapeMesh & InMesh)
```

AST · строки 891–1026

```
893 Если (!CanBeGenerated())
895   Возвращает false
898 Если (InMesh.GetMeshIndex() == MESH_INDEX_PRIMARY)
900   Объявляет — AActor* Actor = GetShapeActor();
902   Цикл — for (int32 PointIdx = 0; PointIdx < Points.Num(); ++PointIdx)
904     Вызывает LocalSnapPoints.Add(FAvaSnapPoint::CreateActorCustomSnapPoint(Actor, Points[PointIdx].Location, PointIdx))
908   Цикл — for (int32 PointIdx = 0; PointIdx < Points.Num(); ++PointIdx)
910     Если (Points[PointIdx].CornerMetrics.bValid)
912       Переходит к следующей итерации — continue;
915     Объявляет — FVector2D PreviousPoint = Points[PointIdx > 0 ? PointIdx - 1 : Points.Num() - 1].Location;
916     Объявляет — FVector2D NextPoint = Points[PointIdx < (Points.Num() - 1) ? PointIdx + 1 : 0].Location;
917     Объявляет — FVector2D LineIn = Points[PointIdx].Location - PreviousPoint;
918     Объявляет — FVector2D LineOut = NextPoint - Points[PointIdx].Location;
919     Объявляет — float BevelSize = GetMaxBevelSizeForPoint(PointIdx) * Points[PointIdx].Settings.BevelSize;
920     Объявляет — bool bConvex = true;
922     Если (Points[PointIdx].Settings.BevelSize > 0)
925       Объявляет — FVector2D MidCornerPoint = ((Points[PointIdx].Location - LineIn.GetSafeNormal() * BevelSize) + (Points[PointIdx].Location + LineOut.GetSafeNormal() * BevelSize)) / 2.f;
929       Записывает в MidCornerPoint значение (MidCornerPoint + Points[PointIdx].Location) / 2.f
931       Записывает в bConvex значение IsLocationInsideShape(MidCornerPoint)
934     Записывает в Points[PointIdx].CornerMetrics значение UAvaShapeRoundedPolygonDynamicMesh::CreateCornerInfo( LineIn, LineOut, Points[PointIdx].Location, BevelSize, Points[PointIdx].Settings.BevelSubdivisions, bConvex )
945   Объявляет — TArray< FVector2D > PointsTV2;
946   Объявляет — TArray< UE::Geometry::FIndex3i> OutTriangles;
948   Цикл — for (int32 PointIdx = 0; PointIdx < Points.Num(); ++PointIdx)
950     Если (Points[PointIdx].CornerMetrics.Angle <= 0.f)
952       Вызывает CacheVertex(InMesh, Points[PointIdx].Location)
953       Вызывает PointsTV2.Add({ Points[PointIdx].Location.X, Points[PointIdx].Location.Y })
954       Переходит к следующей итерации — continue;
957     Вызывает CacheVertex(InMesh, Points[PointIdx].CornerMetrics.Start)
958     Вызывает PointsTV2.Add({ Points[PointIdx].CornerMetrics.Start.Location.X, Points[PointIdx].CornerMetrics.Start.Location.Y })
961     Если (!Points[PointIdx].CornerMetrics.bConvex)
963       Вызывает CacheVertex(InMesh, Points[PointIdx].CornerMetrics.VertexAnchor)
964       Вызывает PointsTV2.Add(FVector2D{ Points[PointIdx].CornerMetrics.VertexAnchor.Location.X, Points[PointIdx].CornerMetrics.VertexAnchor.Location.Y })
968     Вызывает CacheVertex(InMesh, Points[PointIdx].CornerMetrics.End)
969     Вызывает PointsTV2.Add(FVector2D{ Points[PointIdx].CornerMetrics.End.Location.X, Points[PointIdx].CornerMetrics.End.Location.Y })
973   Вызывает PolygonTriangulation::TriangulateSimplePolygon<double>(PointsTV2, OutTriangles, true)
975   Если (OutTriangles.Num() == 0)
977     Возвращает false
980   Объявляет — FVector Normal = FVector::ZeroVector;
980   Операция — ;
981   Объявляет — FVector::FReal BiggestNormal = 0.0;
983   Цикл — for (int32 TriangleIdx = 0; TriangleIdx < OutTriangles.Num() && Normal.Z > -0.1 && Normal.Z < 0.1; ++TriangleIdx)
985     Объявляет — FVector2D AB = { PointsTV2[OutTriangles[TriangleIdx].B].X - PointsTV2[OutTriangles[TriangleIdx].A].X, PointsTV2[OutTriangles[TriangleIdx].B].Y - PointsTV2[OutTriangles[TriangleIdx].A].Y };
988     Объявляет — FVector2D AC = { PointsTV2[OutTriangles[TriangleIdx].C].X - PointsTV2[OutTriangles[TriangleIdx].A].X, PointsTV2[OutTriangles[TriangleIdx].C].Y - PointsTV2[OutTriangles[TriangleIdx].A].Y };
991     Записывает в Normal значение FVector(AB.X, AB.Y, 0.f).GetSafeNormal().Cross(FVector(AC.X, AC.Y, 0.f).GetSafeNormal())
993     Если (FMath::Abs(Normal.Z) > FMath::Abs(BiggestNormal))
995       Записывает в BiggestNormal значение Normal.Z
999   Объявляет — bool bReverse = (BiggestNormal < 0);
1001   Перебор — for (UE::Geometry::FIndex3i Triangle : OutTriangles)
1003     Если (!bReverse)
1005       Вызывает AddTriangle(InMesh, Triangle.A, Triangle.B, Triangle.C)
1007     Иначе
1009       Вызывает AddTriangle(InMesh, Triangle.A, Triangle.C, Triangle.B)
1013   Цикл — for (int32 PointIdx = 0; PointIdx < Points.Num(); ++PointIdx)
1015     Если (Points[PointIdx].CornerMetrics.Angle <= 0.f)
1017       Переходит к следующей итерации — continue;
1020     Вызывает UAvaShapeRoundedPolygonDynamicMesh::CreateRoundedCorner(this, InMesh, Points[PointIdx].Location, Points[PointIdx].CornerMetrics, true)
1025 Возвращает Super::CreateMesh(InMesh)
```

<a id="sym-846843"></a>

## UAvaShapeIrregularPolygonDynamicMesh::CanUpdateMeshInAnyThread

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeIrregularPolygonDynMesh.cpp, строка 1028 · function

```
bool UAvaShapeIrregularPolygonDynamicMesh::CanUpdateMeshInAnyThread() const
```

AST · строки 1028–1031

```
1030 Возвращает GetClass() == UAvaShapeIrregularPolygonDynamicMesh::StaticClass()
```

<a id="sym-846844"></a>

## UAvaShapeLineDynamicMesh::SetLineWidth

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeLineDynMesh.cpp, строка 7 · function

```
void UAvaShapeLineDynamicMesh::SetLineWidth(float InLineWidth)
```

AST · строки 7–21

```
9 Если (InLineWidth == LineWidth)
11   Завершает вызов без значения
14 Если (InLineWidth < 0.f)
16   Завершает вызов без значения
19 Записывает в LineWidth значение InLineWidth
20 Вызывает OnLineWidthChanged()
```

<a id="sym-846845"></a>

## UAvaShapeLineDynamicMesh::SetVector

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeLineDynMesh.cpp, строка 23 · function

```
void UAvaShapeLineDynamicMesh::SetVector(const FVector2D & InVector)
```

AST · строки 23–37

```
25 Если (InVector == Vector)
27   Завершает вызов без значения
30 Если (InVector == FVector2D::ZeroVector)
32   Завершает вызов без значения
35 Записывает в Vector значение InVector
36 Вызывает OnVectorChanged()
```

<a id="sym-846846"></a>

## UAvaShapeLineDynamicMesh::GenerateBorderVertices

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeLineDynMesh.cpp, строка 39 · function

```
void UAvaShapeLineDynamicMesh::GenerateBorderVertices(TArray<FVector2D> & BorderVertices)
```

AST · строки 39–45

```
41 Вызывает Super::GenerateBorderVertices(BorderVertices)
43 Объявляет — TArray<FVector2D> LineVertices = GenerateLineVertices();
44 Вызывает BorderVertices.Append(LineVertices)
```

<a id="sym-846847"></a>

## UAvaShapeLineDynamicMesh::CanUpdateMeshInAnyThread

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeLineDynMesh.cpp, строка 47 · function

```
bool UAvaShapeLineDynamicMesh::CanUpdateMeshInAnyThread() const
```

AST · строки 47–50

```
49 Возвращает GetClass() == UAvaShapeLineDynamicMesh::StaticClass()
```

<a id="sym-846848"></a>

## UAvaShapeLineDynamicMesh::OnLineWidthChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeLineDynMesh.cpp, строка 52 · function

```
void UAvaShapeLineDynamicMesh::OnLineWidthChanged()
```

AST · строки 52–61

```
54 Если (LineWidth < 0.f)
56   Записывает в LineWidth значение 1.f
59 Вызывает UpdateExtent()
60 Вызывает MarkAllMeshesDirty()
```

<a id="sym-846849"></a>

## UAvaShapeLineDynamicMesh::OnVectorChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeLineDynMesh.cpp, строка 63 · function

```
void UAvaShapeLineDynamicMesh::OnVectorChanged()
```

AST · строки 63–72

```
65 Если (Vector == FVector2D::ZeroVector)
67   Записывает в Vector значение FVector2D(1.f, 0.f)
70 Вызывает UpdateExtent()
71 Вызывает MarkAllMeshesDirty()
```

<a id="sym-846850"></a>

## UAvaShapeLineDynamicMesh::UpdateExtent

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeLineDynMesh.cpp, строка 74 · function

```
void UAvaShapeLineDynamicMesh::UpdateExtent()
```

AST · строки 74–91

```
76 Объявляет — TArray<FVector2D> LineVertices = GenerateLineVertices();
78 Если (LineVertices.Num() < 4)
80   Завершает вызов без значения
83 Записывает в Size2D.X значение FMath::Max(FMath::Max(FMath::Max(LineVertices[0].X, LineVertices[1].X), LineVertices[2].X), LineVertices[3].X) - FMath::Min(FMath::Min(FMath::Min(LineVertices[0].X, LineVertices[1].X), LineVertices[2].X), LineVertices[3].X)
86 Записывает в Size2D.Y значение FMath::Max(FMath::Max(FMath::Max(LineVertices[0].Y, LineVertices[1].Y), LineVertices[2].Y), LineVertices[3].Y) - FMath::Min(FMath::Min(FMath::Min(LineVertices[0].Y, LineVertices[1].Y), LineVertices[2].Y), LineVertices[3].Y)
89 Записывает в Size3D.Y значение Size2D.X
90 Записывает в Size3D.Z значение Size2D.Y
```

<a id="sym-846851"></a>

## UAvaShapeLineDynamicMesh::GenerateLineVertices

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeLineDynMesh.cpp, строка 93 · function

```
TArray<FVector2D> UAvaShapeLineDynamicMesh::GenerateLineVertices() const
```

AST · строки 93–111

```
95 Объявляет — TArray<FVector2D> LineVertices;
97 Если (LineWidth <= 0.f || Vector == FVector2D::ZeroVector)
99   Возвращает LineVertices
103 Объявляет — FVector2D SideOffset = Vector.GetSafeNormal().GetRotated(90.f) * LineWidth / 2.f;
105 Вызывает LineVertices.Add(-Vector / 2.f - SideOffset)
106 Вызывает LineVertices.Add(-Vector / 2.f + SideOffset)
107 Вызывает LineVertices.Add(Vector / 2.f + SideOffset)
108 Вызывает LineVertices.Add(Vector / 2.f - SideOffset)
110 Возвращает LineVertices
```

<a id="sym-846852"></a>

## UAvaShapeLineDynamicMesh::IsMeshVisible

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeLineDynMesh.cpp, строка 113 · function

```
bool UAvaShapeLineDynamicMesh::IsMeshVisible(int32 MeshIndex)
```

AST · строки 113–122

```
115 Выбор ветви — switch (MeshIndex)
117   Ветка MESH_INDEX_PRIMARY
118     Возвращает LineWidth > UE_KINDA_SMALL_NUMBER
119   Ветка default
120     Возвращает true
```

<a id="sym-846853"></a>

## UAvaShapeLineDynamicMesh::PostEditChangeProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeLineDynMesh.cpp, строка 125 · function

```
void UAvaShapeLineDynamicMesh::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 125–140

```
127 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
129 Объявляет — static FName LineWidthName = GET_MEMBER_NAME_CHECKED(UAvaShapeLineDynamicMesh, LineWidth);
130 Объявляет — static FName VectorName = GET_MEMBER_NAME_CHECKED(UAvaShapeLineDynamicMesh, Vector);
132 Если (PropertyChangedEvent.MemberProperty->GetFName() == LineWidthName)
134   Вызывает OnLineWidthChanged()
136 Иначе
136   Если (PropertyChangedEvent.MemberProperty->GetFName() == VectorName)
138     Вызывает OnVectorChanged()
```

<a id="sym-846854"></a>

## UAvaShapeNGonDynamicMesh::SetNumSides

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeNGonDynMesh.cpp, строка 7 · function

```
void UAvaShapeNGonDynamicMesh::SetNumSides(uint8 InNumSides)
```

AST · строки 7–21

```
9 Если (NumSides == InNumSides)
11   Завершает вызов без значения
14 Если (InNumSides < UAvaShapeNGonDynamicMesh::MinNumSides || InNumSides > UAvaShapeNGonDynamicMesh::MaxNumSides)
16   Завершает вызов без значения
19 Записывает в NumSides значение InNumSides
20 Вызывает OnNumSidesChanged()
```

<a id="sym-846855"></a>

## UAvaShapeNGonDynamicMesh::PostEditChangeProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeNGonDynMesh.cpp, строка 24 · function

```
void UAvaShapeNGonDynamicMesh::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 24–34

```
26 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
28 Объявляет — static FName NumSidesName = GET_MEMBER_NAME_CHECKED(UAvaShapeNGonDynamicMesh, NumSides);
30 Если (PropertyChangedEvent.MemberProperty->GetFName() == NumSidesName)
32   Вызывает OnNumSidesChanged()
```

<a id="sym-846856"></a>

## UAvaShapeNGonDynamicMesh::OnNumSidesChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeNGonDynMesh.cpp, строка 37 · function

```
void UAvaShapeNGonDynamicMesh::OnNumSidesChanged()
```

AST · строки 37–41

```
39 Записывает в NumSides значение FMath::Clamp(NumSides, UAvaShapeNGonDynamicMesh::MinNumSides, UAvaShapeNGonDynamicMesh::MaxNumSides)
40 Вызывает MarkAllMeshesDirty()
```

<a id="sym-846857"></a>

## UAvaShapeNGonDynamicMesh::GenerateBorderVertices

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeNGonDynMesh.cpp, строка 43 · function

```
void UAvaShapeNGonDynamicMesh::GenerateBorderVertices(TArray<FVector2D> & BorderVertices)
```

AST · строки 43–59

```
45 Вызывает Super::GenerateBorderVertices(BorderVertices)
47 Объявляет — const FVector2D ZeroRotation = FVector2D(0.f, Size2D.Y / 2.f);
48 Объявляет — const FVector2D VScale = { Size2D.X >= Size2D.Y ? Size2D.X / Size2D.Y : 1.f, Size2D.Y >= Size2D.X ? Size2D.Y / Size2D.X : 1.f };
53 Цикл — for (uint8 SideIdx = 0; SideIdx < NumSides; ++SideIdx)
55   Объявляет — FVector2D RotatedZero = ZeroRotation.GetRotated((360.f / NumSides) * -SideIdx);
56   Обновляет RotatedZero операцией *= с VScale
57   Вызывает BorderVertices.Add(RotatedZero)
```

<a id="sym-846858"></a>

## UAvaShapeNGonDynamicMesh::CanUpdateMeshInAnyThread

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeNGonDynMesh.cpp, строка 61 · function

```
bool UAvaShapeNGonDynamicMesh::CanUpdateMeshInAnyThread() const
```

AST · строки 61–64

```
63 Возвращает GetClass() == UAvaShapeNGonDynamicMesh::StaticClass()
```

<a id="sym-846859"></a>

## UAvaShapeRectangleDynamicMesh::SetHorizontalAlignment

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeRectangleDynMesh.cpp, строка 9 · function

```
void UAvaShapeRectangleDynamicMesh::SetHorizontalAlignment(EAvaHorizontalAlignment InHorizontalAlignment)
```

AST · строки 9–18

```
11 Если (HorizontalAlignment == InHorizontalAlignment)
13   Завершает вызов без значения
16 Записывает в HorizontalAlignment значение InHorizontalAlignment
17 Вызывает OnAlignmentChanged()
```

<a id="sym-846860"></a>

## UAvaShapeRectangleDynamicMesh::SetVerticalAlignment

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeRectangleDynMesh.cpp, строка 20 · function

```
void UAvaShapeRectangleDynamicMesh::SetVerticalAlignment(EAvaVerticalAlignment InVerticalAlignment)
```

AST · строки 20–29

```
22 Если (VerticalAlignment == InVerticalAlignment)
24   Завершает вызов без значения
27 Записывает в VerticalAlignment значение InVerticalAlignment
28 Вызывает OnAlignmentChanged()
```

<a id="sym-846861"></a>

## UAvaShapeRectangleDynamicMesh::SetBottomRightBevelSubdivisions

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeRectangleDynMesh.cpp, строка 31 · function

```
void UAvaShapeRectangleDynamicMesh::SetBottomRightBevelSubdivisions(uint8 InBevelSubdivisions)
```

AST · строки 31–45

```
33 Если (BottomRight.BevelSubdivisions == InBevelSubdivisions)
35   Завершает вызов без значения
38 Если (InBevelSubdivisions > UAvaShapeDynamicMeshBase::MaxSubdivisions)
40   Завершает вызов без значения
43 Записывает в BottomRight.BevelSubdivisions значение InBevelSubdivisions
44 Вызывает OnBottomRightBevelSubdivisionsChanged()
```

<a id="sym-846862"></a>

## UAvaShapeRectangleDynamicMesh::GetMaximumBevelSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeRectangleDynMesh.cpp, строка 47 · function

```
float UAvaShapeRectangleDynamicMesh::GetMaximumBevelSize() const
```

AST · строки 47–50

```
49 Возвращает (FMath::Min(Size2D.X, Size2D.Y) / 2.f) - CornerMinMargin
```

<a id="sym-846863"></a>

## UAvaShapeRectangleDynamicMesh::IsSlantAngleValid

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeRectangleDynMesh.cpp, строка 52 · function

```
bool UAvaShapeRectangleDynamicMesh::IsSlantAngleValid() const
```

AST · строки 52–69

```
54 Объявляет — const FVector2D TopLeftCorner(LeftSlant < 0.f ? 0.f : Size2D.Y * FMath::Tan(FMath::DegreesToRadians(LeftSlant)), Size2D.Y);
55 Объявляет — const FVector2D TopRightCorner(RightSlant >= 0.f ? Size2D.X : Size2D.X + Size2D.Y * FMath::Tan(FMath::DegreesToRadians(RightSlant)), Size2D.Y);
56 Объявляет — const FVector2D BottomLeftCorner(LeftSlant >= 0.f ? 0.f : -Size2D.Y * FMath::Tan(FMath::DegreesToRadians(LeftSlant)), 0.f);
57 Объявляет — const FVector2D BottomRightCorner(RightSlant < 0.f ? Size2D.X : Size2D.X - Size2D.Y * FMath::Tan(FMath::DegreesToRadians(RightSlant)), 0.f);
59 Если (TopRightCorner.X + UE_KINDA_SMALL_NUMBER <= TopLeftCorner.X)
61   Возвращает false
63 Если (BottomRightCorner.X + UE_KINDA_SMALL_NUMBER <= BottomLeftCorner.X)
65   Возвращает false
68 Возвращает true
```

<a id="sym-846864"></a>

## UAvaShapeRectangleDynamicMesh::GetValidRangeLeftSlantAngle

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeRectangleDynMesh.cpp, строка 71 · function

```
FVector2D UAvaShapeRectangleDynamicMesh::GetValidRangeLeftSlantAngle() const
```

AST · строки 71–92

```
73 Объявляет — const float MaxX = FMath::Clamp(Size2D.Y, 0, Size2D.X);
76 Объявляет — FVector2D TopLeftCorner(0.f, Size2D.Y);
77 Объявляет — FVector2D BottomLeftCorner(0.f, 0.f);
80 Записывает в TopLeftCorner.X значение MaxX
81 Записывает в BottomLeftCorner.X значение 0.f
83 Объявляет — const float MaxLeftSlant = 90 - FMath::RadiansToDegrees(FMath::Atan2(TopLeftCorner.Y - BottomLeftCorner.Y, TopLeftCorner.X - BottomLeftCorner.X));
86 Записывает в TopLeftCorner.X значение 0
87 Записывает в BottomLeftCorner.X значение -MaxX
89 Объявляет — const float MinLeftSlant = -90 + FMath::RadiansToDegrees(FMath::Atan2(TopLeftCorner.Y - BottomLeftCorner.Y, TopLeftCorner.X - BottomLeftCorner.X));
91 Возвращает FVector2D(MinLeftSlant, MaxLeftSlant)
```

<a id="sym-846865"></a>

## UAvaShapeRectangleDynamicMesh::GetValidRangeRightSlantAngle

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeRectangleDynMesh.cpp, строка 94 · function

```
FVector2D UAvaShapeRectangleDynamicMesh::GetValidRangeRightSlantAngle() const
```

AST · строки 94–115

```
96 Объявляет — const float MaxX = FMath::Clamp(Size2D.Y, 0, Size2D.X);
99 Объявляет — FVector2D TopRightCorner(Size2D.X, Size2D.Y);
100 Объявляет — FVector2D BottomRightCorner(Size2D.X, 0.f);
103 Записывает в TopRightCorner.X значение Size2D.X + MaxX
104 Записывает в BottomRightCorner.X значение Size2D.X
106 Объявляет — const float MaxLeftSlant = 90 - FMath::RadiansToDegrees(FMath::Atan2(TopRightCorner.Y - BottomRightCorner.Y, TopRightCorner.X - BottomRightCorner.X));
109 Записывает в TopRightCorner.X значение Size2D.X
110 Записывает в BottomRightCorner.X значение Size2D.X - MaxX
112 Объявляет — const float MinLeftSlant = -90 + FMath::RadiansToDegrees(FMath::Atan2(TopRightCorner.Y - BottomRightCorner.Y, TopRightCorner.X - BottomRightCorner.X));
114 Возвращает FVector2D(MinLeftSlant, MaxLeftSlant)
```

<a id="sym-846866"></a>

## UAvaShapeRectangleDynamicMesh::GetValidSlantAngle

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeRectangleDynMesh.cpp, строка 117 · function

```
void UAvaShapeRectangleDynamicMesh::GetValidSlantAngle(float & OutLeftSlant,float & OutRightSlant) const
```

AST · строки 117–147

```
119 Объявляет — const FVector2D OutRangeLeft = GetValidRangeLeftSlantAngle();
120 Объявляет — const FVector2D OutRangeRight = GetValidRangeRightSlantAngle();
123 Записывает в OutLeftSlant значение FMath::Clamp(LeftSlant, OutRangeLeft.X, OutRangeLeft.Y)
124 Записывает в OutRightSlant значение FMath::Clamp(RightSlant, OutRangeRight.X, OutRangeRight.Y)
126 Если (OutLeftSlant == 0 || OutRightSlant == 0)
128   Завершает вызов без значения
131 Объявляет — const float MaxSizeX = Size2D.X;
134 Объявляет — const float LeftSlantSizeX = Size2D.Y * FMath::Tan(FMath::DegreesToRadians(OutLeftSlant));
135 Объявляет — const float RightSlantSizeX = -Size2D.Y * FMath::Tan(FMath::DegreesToRadians(OutRightSlant));
137 Объявляет — const float SizeX = FMath::Abs(LeftSlantSizeX + RightSlantSizeX);
139 Если (SizeX >= MaxSizeX)
141   Объявляет — const float SizeRatio = MaxSizeX / SizeX;
144   Записывает в OutLeftSlant значение FMath::RadiansToDegrees(FMath::Atan(LeftSlantSizeX * SizeRatio / Size2D.Y))
145   Записывает в OutRightSlant значение FMath::Sign(LeftSlant * RightSlant) * FMath::RadiansToDegrees(FMath::Atan(RightSlantSizeX * SizeRatio / Size2D.Y))
```

<a id="sym-846867"></a>

## UAvaShapeRectangleDynamicMesh::SetLeftSlant

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeRectangleDynMesh.cpp, строка 149 · function

```
void UAvaShapeRectangleDynamicMesh::SetLeftSlant(float InSlant)
```

AST · строки 149–163

```
151 Если (LeftSlant == InSlant)
153   Завершает вызов без значения
156 Если (InSlant < MinSlantAngle || InSlant > MaxSlantAngle)
158   Завершает вызов без значения
161 Записывает в LeftSlant значение InSlant
162 Вызывает OnLeftSlantChanged()
```

<a id="sym-846868"></a>

## UAvaShapeRectangleDynamicMesh::SetRightSlant

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeRectangleDynMesh.cpp, строка 165 · function

```
void UAvaShapeRectangleDynamicMesh::SetRightSlant(float InSlant)
```

AST · строки 165–179

```
167 Если (RightSlant == InSlant)
169   Завершает вызов без значения
172 Если (InSlant < MinSlantAngle || InSlant > MaxSlantAngle)
174   Завершает вызов без значения
177 Записывает в RightSlant значение InSlant
178 Вызывает OnRightSlantChanged()
```

<a id="sym-846869"></a>

## UAvaShapeRectangleDynamicMesh::SetGlobalBevelSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeRectangleDynMesh.cpp, строка 181 · function

```
void UAvaShapeRectangleDynamicMesh::SetGlobalBevelSize(float InBevelSize)
```

AST · строки 181–190

```
183 Если (InBevelSize < 0 || InBevelSize > GetMaximumBevelSize())
185   Завершает вызов без значения
188 Записывает в GlobalBevelSize значение InBevelSize
189 Вызывает OnGlobalBevelSizeChanged()
```

<a id="sym-846870"></a>

## UAvaShapeRectangleDynamicMesh::SetGlobalBevelSubdivisions

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeRectangleDynMesh.cpp, строка 192 · function

```
void UAvaShapeRectangleDynamicMesh::SetGlobalBevelSubdivisions(uint8 InGlobalBevelSubdivisions)
```

AST · строки 192–201

```
194 Если (InGlobalBevelSubdivisions > UAvaShapeDynamicMeshBase::MaxSubdivisions)
196   Завершает вызов без значения
199 Записывает в GlobalBevelSubdivisions значение InGlobalBevelSubdivisions
200 Вызывает OnGlobalBevelSubdivisionsChanged()
```

<a id="sym-846871"></a>

## UAvaShapeRectangleDynamicMesh::SetTopLeft

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeRectangleDynMesh.cpp, строка 203 · function

```
void UAvaShapeRectangleDynamicMesh::SetTopLeft(const FAvaShapeRectangleCornerSettings & InCornerSettings)
```

AST · строки 203–208

```
205 Вызывает SetTopLeftCornerType(InCornerSettings.Type)
206 Вызывает SetTopLeftBevelSize(InCornerSettings.BevelSize)
207 Вызывает SetTopLeftBevelSubdivisions(InCornerSettings.BevelSubdivisions)
```

<a id="sym-846872"></a>

## UAvaShapeRectangleDynamicMesh::SetTopRight

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeRectangleDynMesh.cpp, строка 210 · function

```
void UAvaShapeRectangleDynamicMesh::SetTopRight(const FAvaShapeRectangleCornerSettings & InCornerSettings)
```

AST · строки 210–215

```
212 Вызывает SetTopRightCornerType(InCornerSettings.Type)
213 Вызывает SetTopRightBevelSize(InCornerSettings.BevelSize)
214 Вызывает SetTopRightBevelSubdivisions(InCornerSettings.BevelSubdivisions)
```

<a id="sym-846873"></a>

## UAvaShapeRectangleDynamicMesh::SetBottomLeft

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeRectangleDynMesh.cpp, строка 217 · function

```
void UAvaShapeRectangleDynamicMesh::SetBottomLeft(const FAvaShapeRectangleCornerSettings & InCornerSettings)
```

AST · строки 217–222

```
219 Вызывает SetBottomLeftCornerType(InCornerSettings.Type)
220 Вызывает SetBottomLeftBevelSize(InCornerSettings.BevelSize)
221 Вызывает SetBottomLeftBevelSubdivisions(InCornerSettings.BevelSubdivisions)
```

<a id="sym-846874"></a>

## UAvaShapeRectangleDynamicMesh::SetBottomRight

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeRectangleDynMesh.cpp, строка 224 · function

```
void UAvaShapeRectangleDynamicMesh::SetBottomRight(const FAvaShapeRectangleCornerSettings & InCornerSettings)
```

AST · строки 224–229

```
226 Вызывает SetBottomRightCornerType(InCornerSettings.Type)
227 Вызывает SetBottomRightBevelSize(InCornerSettings.BevelSize)
228 Вызывает SetBottomRightBevelSubdivisions(InCornerSettings.BevelSubdivisions)
```

<a id="sym-846875"></a>

## UAvaShapeRectangleDynamicMesh::SetTopLeftCornerType

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeRectangleDynMesh.cpp, строка 231 · function

```
void UAvaShapeRectangleDynamicMesh::SetTopLeftCornerType(EAvaShapeCornerType InType)
```

AST · строки 231–240

```
233 Если (TopLeft.Type == InType)
235   Завершает вызов без значения
238 Записывает в TopLeft.Type значение InType
239 Вызывает OnTopLeftCornerTypeChanged()
```

<a id="sym-846876"></a>

## UAvaShapeRectangleDynamicMesh::SetTopLeftBevelSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeRectangleDynMesh.cpp, строка 242 · function

```
void UAvaShapeRectangleDynamicMesh::SetTopLeftBevelSize(float InSize)
```

AST · строки 242–256

```
244 Если (InSize == TopLeft.BevelSize)
246   Завершает вызов без значения
249 Если (InSize < 0 || InSize > GetMaximumBevelSize())
251   Завершает вызов без значения
254 Записывает в TopLeft.BevelSize значение InSize
255 Вызывает OnTopLeftBevelSizeChanged()
```

<a id="sym-846877"></a>

## UAvaShapeRectangleDynamicMesh::SetTopLeftBevelSubdivisions

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeRectangleDynMesh.cpp, строка 258 · function

```
void UAvaShapeRectangleDynamicMesh::SetTopLeftBevelSubdivisions(uint8 InBevelSubdivisions)
```

AST · строки 258–272

```
260 Если (TopLeft.BevelSubdivisions == InBevelSubdivisions)
262   Завершает вызов без значения
265 Если (InBevelSubdivisions > UAvaShapeDynamicMeshBase::MaxSubdivisions)
267   Завершает вызов без значения
270 Записывает в TopLeft.BevelSubdivisions значение InBevelSubdivisions
271 Вызывает OnTopLeftBevelSubdivisionsChanged()
```

<a id="sym-846878"></a>

## UAvaShapeRectangleDynamicMesh::SetTopRightCornerType

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeRectangleDynMesh.cpp, строка 274 · function

```
void UAvaShapeRectangleDynamicMesh::SetTopRightCornerType(EAvaShapeCornerType InType)
```

AST · строки 274–283

```
276 Если (TopRight.Type == InType)
278   Завершает вызов без значения
281 Записывает в TopRight.Type значение InType
282 Вызывает OnTopRightCornerTypeChanged()
```

<a id="sym-846879"></a>

## UAvaShapeRectangleDynamicMesh::SetTopRightBevelSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeRectangleDynMesh.cpp, строка 285 · function

```
void UAvaShapeRectangleDynamicMesh::SetTopRightBevelSize(float InSize)
```

AST · строки 285–299

```
287 Если (InSize == TopRight.BevelSize)
289   Завершает вызов без значения
292 Если (InSize < 0 || InSize > GetMaximumBevelSize())
294   Завершает вызов без значения
297 Записывает в TopRight.BevelSize значение InSize
298 Вызывает OnTopRightBevelSizeChanged()
```

<a id="sym-846880"></a>

## UAvaShapeRectangleDynamicMesh::SetTopRightBevelSubdivisions

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeRectangleDynMesh.cpp, строка 301 · function

```
void UAvaShapeRectangleDynamicMesh::SetTopRightBevelSubdivisions(uint8 InBevelSubdivisions)
```

AST · строки 301–315

```
303 Если (TopRight.BevelSubdivisions == InBevelSubdivisions)
305   Завершает вызов без значения
308 Если (InBevelSubdivisions > UAvaShapeDynamicMeshBase::MaxSubdivisions)
310   Завершает вызов без значения
313 Записывает в TopRight.BevelSubdivisions значение InBevelSubdivisions
314 Вызывает OnTopRightBevelSubdivisionsChanged()
```

<a id="sym-846881"></a>

## UAvaShapeRectangleDynamicMesh::SetBottomLeftCornerType

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeRectangleDynMesh.cpp, строка 317 · function

```
void UAvaShapeRectangleDynamicMesh::SetBottomLeftCornerType(EAvaShapeCornerType InType)
```

AST · строки 317–326

```
319 Если (BottomLeft.Type == InType)
321   Завершает вызов без значения
324 Записывает в BottomLeft.Type значение InType
325 Вызывает OnBottomLeftCornerTypeChanged()
```

<a id="sym-846882"></a>

## UAvaShapeRectangleDynamicMesh::SetBottomLeftBevelSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeRectangleDynMesh.cpp, строка 328 · function

```
void UAvaShapeRectangleDynamicMesh::SetBottomLeftBevelSize(float InSize)
```

AST · строки 328–342

```
330 Если (InSize == BottomLeft.BevelSize)
332   Завершает вызов без значения
335 Если (InSize < 0 || InSize > GetMaximumBevelSize())
337   Завершает вызов без значения
340 Записывает в BottomLeft.BevelSize значение InSize
341 Вызывает OnBottomLeftBevelSizeChanged()
```

<a id="sym-846883"></a>

## UAvaShapeRectangleDynamicMesh::SetBottomLeftBevelSubdivisions

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeRectangleDynMesh.cpp, строка 344 · function

```
void UAvaShapeRectangleDynamicMesh::SetBottomLeftBevelSubdivisions(uint8 InBevelSubdivisions)
```

AST · строки 344–358

```
346 Если (BottomLeft.BevelSubdivisions == InBevelSubdivisions)
348   Завершает вызов без значения
351 Если (InBevelSubdivisions > UAvaShapeDynamicMeshBase::MaxSubdivisions)
353   Завершает вызов без значения
356 Записывает в BottomLeft.BevelSubdivisions значение InBevelSubdivisions
357 Вызывает OnBottomLeftBevelSubdivisionsChanged()
```

<a id="sym-846884"></a>

## UAvaShapeRectangleDynamicMesh::SetBottomRightCornerType

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeRectangleDynMesh.cpp, строка 360 · function

```
void UAvaShapeRectangleDynamicMesh::SetBottomRightCornerType(EAvaShapeCornerType InType)
```

AST · строки 360–369

```
362 Если (BottomRight.Type == InType)
364   Завершает вызов без значения
367 Записывает в BottomRight.Type значение InType
368 Вызывает OnBottomRightCornerTypeChanged()
```

<a id="sym-846885"></a>

## UAvaShapeRectangleDynamicMesh::SetBottomRightBevelSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeRectangleDynMesh.cpp, строка 371 · function

```
void UAvaShapeRectangleDynamicMesh::SetBottomRightBevelSize(float InSize)
```

AST · строки 371–385

```
373 Если (InSize == BottomRight.BevelSize)
375   Завершает вызов без значения
378 Если (InSize < 0 || InSize > GetMaximumBevelSize())
380   Завершает вызов без значения
383 Записывает в BottomRight.BevelSize значение InSize
384 Вызывает OnBottomRightBevelSizeChanged()
```

<a id="sym-846886"></a>

## UAvaShapeRectangleDynamicMesh::OnAlignmentChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeRectangleDynMesh.cpp, строка 387 · function

```
void UAvaShapeRectangleDynamicMesh::OnAlignmentChanged()
```

Передаёт управление MarkAllMeshesDirty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 387–390

```
389 Вызывает MarkAllMeshesDirty()
```

<a id="sym-846887"></a>

## UAvaShapeRectangleDynamicMesh::OnLeftSlantChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeRectangleDynMesh.cpp, строка 392 · function

```
void UAvaShapeRectangleDynamicMesh::OnLeftSlantChanged()
```

Передаёт управление MarkAllMeshesDirty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 392–395

```
394 Вызывает MarkAllMeshesDirty()
```

<a id="sym-846888"></a>

## UAvaShapeRectangleDynamicMesh::OnRightSlantChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeRectangleDynMesh.cpp, строка 397 · function

```
void UAvaShapeRectangleDynamicMesh::OnRightSlantChanged()
```

Передаёт управление MarkAllMeshesDirty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 397–400

```
399 Вызывает MarkAllMeshesDirty()
```

<a id="sym-846889"></a>

## UAvaShapeRectangleDynamicMesh::OnGlobalBevelSizeChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeRectangleDynMesh.cpp, строка 402 · function

```
void UAvaShapeRectangleDynamicMesh::OnGlobalBevelSizeChanged()
```

AST · строки 402–409

```
404 Записывает в GlobalBevelSize значение FMath::Clamp(GlobalBevelSize, 0, GetMaximumBevelSize())
405 Вызывает SetTopLeftBevelSize(GlobalBevelSize)
406 Вызывает SetTopRightBevelSize(GlobalBevelSize)
407 Вызывает SetBottomLeftBevelSize(GlobalBevelSize)
408 Вызывает SetBottomRightBevelSize(GlobalBevelSize)
```

<a id="sym-846890"></a>

## UAvaShapeRectangleDynamicMesh::OnGlobalBevelSubdivisionsChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeRectangleDynMesh.cpp, строка 411 · function

```
void UAvaShapeRectangleDynamicMesh::OnGlobalBevelSubdivisionsChanged()
```

AST · строки 411–417

```
413 Вызывает SetTopLeftBevelSubdivisions(GlobalBevelSubdivisions)
414 Вызывает SetTopRightBevelSubdivisions(GlobalBevelSubdivisions)
415 Вызывает SetBottomLeftBevelSubdivisions(GlobalBevelSubdivisions)
416 Вызывает SetBottomRightBevelSubdivisions(GlobalBevelSubdivisions)
```

<a id="sym-846891"></a>

## UAvaShapeRectangleDynamicMesh::OnTopLeftBevelSizeChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeRectangleDynMesh.cpp, строка 419 · function

```
void UAvaShapeRectangleDynamicMesh::OnTopLeftBevelSizeChanged()
```

AST · строки 419–432

```
421 Записывает в TopLeft.BevelSize значение FMath::Clamp(TopLeft.BevelSize, 0.f, GetMaximumBevelSize())
423 Если (TopLeft.BevelSize > 0.f)
425   Если (TopLeft.Type == EAvaShapeCornerType::Point)
427     Записывает в TopLeft.Type значение EAvaShapeCornerType::CurveIn
431 Вызывает MarkAllMeshesDirty()
```

<a id="sym-846892"></a>

## UAvaShapeRectangleDynamicMesh::OnTopLeftCornerTypeChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeRectangleDynMesh.cpp, строка 434 · function

```
void UAvaShapeRectangleDynamicMesh::OnTopLeftCornerTypeChanged()
```

AST · строки 434–445

```
436 Если (TopLeft.Type != EAvaShapeCornerType::Point)
438   Если (TopLeft.BevelSize == 0.f)
440     Записывает в TopLeft.BevelSize значение GetMaximumBevelSize() / 4.f
444 Вызывает MarkAllMeshesDirty()
```

<a id="sym-846893"></a>

## UAvaShapeRectangleDynamicMesh::OnTopLeftBevelSubdivisionsChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeRectangleDynMesh.cpp, строка 447 · function

```
void UAvaShapeRectangleDynamicMesh::OnTopLeftBevelSubdivisionsChanged()
```

AST · строки 447–463

```
449 Если (TopLeft.BevelSubdivisions != 0)
451   Если (TopLeft.Type == EAvaShapeCornerType::Point)
453     Записывает в TopLeft.Type значение EAvaShapeCornerType::CurveIn
456   Если (TopLeft.BevelSize == 0.f)
458     Записывает в TopLeft.BevelSize значение GetMaximumBevelSize() / 4.f
462 Вызывает MarkAllMeshesDirty()
```

<a id="sym-846894"></a>

## UAvaShapeRectangleDynamicMesh::OnBottomLeftBevelSizeChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeRectangleDynMesh.cpp, строка 465 · function

```
void UAvaShapeRectangleDynamicMesh::OnBottomLeftBevelSizeChanged()
```

AST · строки 465–478

```
467 Записывает в BottomLeft.BevelSize значение FMath::Clamp(BottomLeft.BevelSize, 0.f, GetMaximumBevelSize())
469 Если (BottomLeft.BevelSize > 0.f)
471   Если (BottomLeft.Type == EAvaShapeCornerType::Point)
473     Записывает в BottomLeft.Type значение EAvaShapeCornerType::CurveIn
477 Вызывает MarkAllMeshesDirty()
```

<a id="sym-846895"></a>

## UAvaShapeRectangleDynamicMesh::OnBottomLeftCornerTypeChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeRectangleDynMesh.cpp, строка 480 · function

```
void UAvaShapeRectangleDynamicMesh::OnBottomLeftCornerTypeChanged()
```

AST · строки 480–491

```
482 Если (BottomLeft.Type != EAvaShapeCornerType::Point)
484   Если (BottomLeft.BevelSize == 0.f)
486     Записывает в BottomLeft.BevelSize значение GetMaximumBevelSize() / 4.f
490 Вызывает MarkAllMeshesDirty()
```

<a id="sym-846896"></a>

## UAvaShapeRectangleDynamicMesh::OnBottomLeftBevelSubdivisionsChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeRectangleDynMesh.cpp, строка 493 · function

```
void UAvaShapeRectangleDynamicMesh::OnBottomLeftBevelSubdivisionsChanged()
```

AST · строки 493–509

```
495 Если (BottomLeft.BevelSubdivisions != 0)
497   Если (BottomLeft.Type == EAvaShapeCornerType::Point)
499     Записывает в BottomLeft.Type значение EAvaShapeCornerType::CurveIn
502   Если (BottomLeft.BevelSize == 0.f)
504     Записывает в BottomLeft.BevelSize значение GetMaximumBevelSize() / 4.f
508 Вызывает MarkAllMeshesDirty()
```

<a id="sym-846897"></a>

## UAvaShapeRectangleDynamicMesh::OnTopRightBevelSizeChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeRectangleDynMesh.cpp, строка 511 · function

```
void UAvaShapeRectangleDynamicMesh::OnTopRightBevelSizeChanged()
```

AST · строки 511–524

```
513 Записывает в TopRight.BevelSize значение FMath::Clamp(TopRight.BevelSize, 0.f, GetMaximumBevelSize())
515 Если (TopRight.BevelSize > 0.f)
517   Если (TopRight.Type == EAvaShapeCornerType::Point)
519     Записывает в TopRight.Type значение EAvaShapeCornerType::CurveIn
523 Вызывает MarkAllMeshesDirty()
```

<a id="sym-846898"></a>

## UAvaShapeRectangleDynamicMesh::OnTopRightCornerTypeChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeRectangleDynMesh.cpp, строка 526 · function

```
void UAvaShapeRectangleDynamicMesh::OnTopRightCornerTypeChanged()
```

AST · строки 526–537

```
528 Если (TopRight.Type != EAvaShapeCornerType::Point)
530   Если (TopRight.BevelSize == 0.f)
532     Записывает в TopRight.BevelSize значение GetMaximumBevelSize() / 4.f
536 Вызывает MarkAllMeshesDirty()
```

<a id="sym-846899"></a>

## UAvaShapeRectangleDynamicMesh::OnTopRightBevelSubdivisionsChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeRectangleDynMesh.cpp, строка 539 · function

```
void UAvaShapeRectangleDynamicMesh::OnTopRightBevelSubdivisionsChanged()
```

AST · строки 539–555

```
541 Если (TopRight.BevelSubdivisions != 0)
543   Если (TopRight.Type == EAvaShapeCornerType::Point)
545     Записывает в TopRight.Type значение EAvaShapeCornerType::CurveIn
548   Если (TopRight.BevelSize == 0.f)
550     Записывает в TopRight.BevelSize значение GetMaximumBevelSize() / 4.f
554 Вызывает MarkAllMeshesDirty()
```

<a id="sym-846900"></a>

## UAvaShapeRectangleDynamicMesh::OnBottomRightBevelSizeChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeRectangleDynMesh.cpp, строка 557 · function

```
void UAvaShapeRectangleDynamicMesh::OnBottomRightBevelSizeChanged()
```

AST · строки 557–570

```
559 Записывает в BottomRight.BevelSize значение FMath::Clamp(BottomRight.BevelSize, 0.f, GetMaximumBevelSize())
561 Если (BottomRight.BevelSize > 0.f)
563   Если (BottomRight.Type == EAvaShapeCornerType::Point)
565     Записывает в BottomRight.Type значение EAvaShapeCornerType::CurveIn
569 Вызывает MarkAllMeshesDirty()
```

<a id="sym-846901"></a>

## UAvaShapeRectangleDynamicMesh::OnBottomRightCornerTypeChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeRectangleDynMesh.cpp, строка 572 · function

```
void UAvaShapeRectangleDynamicMesh::OnBottomRightCornerTypeChanged()
```

AST · строки 572–583

```
574 Если (BottomRight.Type != EAvaShapeCornerType::Point)
576   Если (BottomRight.BevelSize == 0.f)
578     Записывает в BottomRight.BevelSize значение GetMaximumBevelSize() / 4.f
582 Вызывает MarkAllMeshesDirty()
```

<a id="sym-846902"></a>

## UAvaShapeRectangleDynamicMesh::OnBottomRightBevelSubdivisionsChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeRectangleDynMesh.cpp, строка 585 · function

```
void UAvaShapeRectangleDynamicMesh::OnBottomRightBevelSubdivisionsChanged()
```

AST · строки 585–601

```
587 Если (BottomRight.BevelSubdivisions != 0)
589   Если (BottomRight.Type == EAvaShapeCornerType::Point)
591     Записывает в BottomRight.Type значение EAvaShapeCornerType::CurveIn
594   Если (BottomRight.BevelSize == 0.f)
596     Записывает в BottomRight.BevelSize значение GetMaximumBevelSize() / 4.f
600 Вызывает MarkAllMeshesDirty()
```

<a id="sym-846903"></a>

## UAvaShapeRectangleDynamicMesh::GenerateBaseMeshSections

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeRectangleDynMesh.cpp, строка 603 · function

```
bool UAvaShapeRectangleDynamicMesh::GenerateBaseMeshSections(FAvaShapeMesh & PrimaryMesh)
```

AST · строки 603–1139

```
605 Объявляет — const static FVector2D PlusX = FVector2D(1.f, 0.f);
606 Объявляет — const static FVector2D MinuxX = FVector2D(-1.f, 0.f);
608 Объявляет — FVector2D AnchorOffset = FVector2D::ZeroVector;
610 Выбор ветви — switch (HorizontalAlignment)
612   Ветка EAvaHorizontalAlignment::Left
613     Записывает в AnchorOffset.X значение Size2D.X / 2.f
614     Выходит из ближайшего цикла или switch — break;
616   Ветка EAvaHorizontalAlignment::Right
617     Записывает в AnchorOffset.X значение -Size2D.X / 2.f
618     Выходит из ближайшего цикла или switch — break;
620   Ветка default
622     Выходит из ближайшего цикла или switch — break;
625 Выбор ветви — switch (VerticalAlignment)
627   Ветка EAvaVerticalAlignment::Top
628     Записывает в AnchorOffset.Y значение -Size2D.Y / 2.f
629     Выходит из ближайшего цикла или switch — break;
631   Ветка EAvaVerticalAlignment::Bottom
632     Записывает в AnchorOffset.Y значение Size2D.Y / 2.f
633     Выходит из ближайшего цикла или switch — break;
635   Ветка default
637     Выходит из ближайшего цикла или switch — break;
640 Объявляет — const float MaxBevelSize = GetMaximumBevelSize();
642 Объявляет — FAvaShapeRectangleCornerSettings TopLeftCopy = TopLeft;
643 Объявляет — FAvaShapeRectangleCornerSettings TopRightCopy = TopRight;
644 Объявляет — FAvaShapeRectangleCornerSettings BottomLeftCopy = BottomLeft;
645 Объявляет — FAvaShapeRectangleCornerSettings BottomRightCopy = BottomRight;
647 Записывает в TopLeftCopy.BevelSize значение FMath::Min(TopLeftCopy.BevelSize, MaxBevelSize)
648 Записывает в TopRightCopy.BevelSize значение FMath::Min(TopRightCopy.BevelSize, MaxBevelSize)
649 Записывает в BottomLeftCopy.BevelSize значение FMath::Min(BottomLeftCopy.BevelSize, MaxBevelSize)
650 Записывает в BottomRightCopy.BevelSize значение FMath::Min(BottomRightCopy.BevelSize, MaxBevelSize)
652 Объявляет — float LeftSlantCopy;
653 Объявляет — float RightSlantCopy;
654 Вызывает GetValidSlantAngle(LeftSlantCopy, RightSlantCopy)
656 Объявляет — FAvaShapeCachedVertex2D TopLeftCorner = FVector2D(LeftSlantCopy < 0.f ? 0.f : Size2D.Y * FMath::Tan(FMath::DegreesToRadians(LeftSlantCopy)), Size2D.Y);
657 Объявляет — FAvaShapeCachedVertex2D TopRightCorner = FVector2D(RightSlantCopy >= 0.f ? Size2D.X : Size2D.X + Size2D.Y * FMath::Tan(FMath::DegreesToRadians(RightSlantCopy)), Size2D.Y);
658 Объявляет — FAvaShapeCachedVertex2D BottomLeftCorner = FVector2D(LeftSlantCopy >= 0.f ? 0.f : -Size2D.Y * FMath::Tan(FMath::DegreesToRadians(LeftSlantCopy)), 0.f);
659 Объявляет — FAvaShapeCachedVertex2D BottomRightCorner = FVector2D(RightSlantCopy < 0.f ? Size2D.X : Size2D.X - Size2D.Y * FMath::Tan(FMath::DegreesToRadians(RightSlantCopy)), 0.f);
661 Объявляет — const bool bTopLeftCornerRounded = TopLeftCopy.IsBeveled();
662 Объявляет — const bool bTopRightCornerRounded = TopRightCopy.IsBeveled();
663 Объявляет — const bool bBottomLeftCornerRounded = BottomLeftCopy.IsBeveled();
664 Объявляет — const bool bBottomRightCornerRounded = BottomRightCopy.IsBeveled();
667 Если (!bTopLeftCornerRounded && !bBottomLeftCornerRounded && !bTopRightCornerRounded && !bBottomRightCornerRounded)
670   Обновляет TopLeftCorner.Location операцией += с AnchorOffset
671   Обновляет TopRightCorner.Location операцией += с AnchorOffset
672   Обновляет BottomLeftCorner.Location операцией += с AnchorOffset
673   Обновляет BottomRightCorner.Location операцией += с AnchorOffset
675   Вызывает AddTriangle(PrimaryMesh, TopLeftCorner, BottomLeftCorner, TopRightCorner)
676   Вызывает AddTriangle(PrimaryMesh, BottomLeftCorner, BottomRightCorner, TopRightCorner)
678   Записывает в TopLeftCopy.CornerPositionCache значение AnchorOffset + FVector2D(-Size2D.X / 2.f, Size2D.Y / 2.f)
679   Записывает в TopRightCopy.CornerPositionCache значение AnchorOffset + FVector2D(Size2D.X / 2.f, Size2D.Y / 2.f)
680   Записывает в BottomLeftCopy.CornerPositionCache значение AnchorOffset + FVector2D(-Size2D.X / 2.f, -Size2D.Y / 2.f)
681   Записывает в BottomRightCopy.CornerPositionCache значение AnchorOffset + FVector2D(Size2D.X / 2.f, -Size2D.Y / 2.f)
684   Вызывает LocalSnapPoints.Add(FAvaSnapPoint::CreateLocalActorIndexedSnapPoint(EAvaAnchors::TopLeft, TopLeftCorner.Location - Size2D / 2.f, static_cast<int32>(EAvaShapeRectangleCornerTypeIndex::Point)))
686   Вызывает LocalSnapPoints.Add(FAvaSnapPoint::CreateLocalActorIndexedSnapPoint(EAvaAnchors::TopRight, TopRightCorner.Location - Size2D / 2.f, static_cast<int32>(EAvaShapeRectangleCornerTypeIndex::Point)))
688   Вызывает LocalSnapPoints.Add(FAvaSnapPoint::CreateLocalActorIndexedSnapPoint(EAvaAnchors::BottomLeft, BottomLeftCorner.Location - Size2D / 2.f, static_cast<int32>(EAvaShapeRectangleCornerTypeIndex::Point)))
690   Вызывает LocalSnapPoints.Add(FAvaSnapPoint::CreateLocalActorIndexedSnapPoint(EAvaAnchors::BottomRight, BottomRightCorner.Location - Size2D / 2.f, static_cast<int32>(EAvaShapeRectangleCornerTypeIndex::Point)))
693   Возвращает true
696 Объявляет — const bool bTopLeftCornerCurveOut = (bTopLeftCornerRounded && TopLeftCopy.Type == EAvaShapeCornerType::CurveOut);
697 Объявляет — const bool bTopRightCornerCurveOut = (bTopRightCornerRounded && TopRightCopy.Type == EAvaShapeCornerType::CurveOut);
698 Объявляет — const bool bBottomLeftCornerCurveOut = (bBottomLeftCornerRounded && BottomLeftCopy.Type == EAvaShapeCornerType::CurveOut);
699 Объявляет — const bool bBottomRightCornerCurveOut = (bBottomRightCornerRounded && BottomRightCopy.Type == EAvaShapeCornerType::CurveOut);
701 Если (bTopLeftCornerCurveOut)
703   Обновляет TopLeftCorner.Location.X операцией += с TopLeftCopy.BevelSize
705   Если (!bBottomLeftCornerCurveOut)
707     Обновляет BottomLeftCorner.Location.X операцией += с TopLeftCopy.BevelSize
711 Если (bTopRightCornerCurveOut)
713   Обновляет TopRightCorner.Location.X операцией -= с TopRightCopy.BevelSize
715   Если (!bBottomRightCornerCurveOut)
717     Обновляет BottomRightCorner.Location.X операцией -= с TopRightCopy.BevelSize
721 Если (bBottomLeftCornerCurveOut)
723   Обновляет BottomLeftCorner.Location.X операцией += с BottomLeftCopy.BevelSize
725   Если (!bTopLeftCornerCurveOut)
727     Обновляет TopLeftCorner.Location.X операцией += с BottomLeftCopy.BevelSize
731 Если (bBottomRightCornerCurveOut)
733   Обновляет BottomRightCorner.Location.X операцией -= с BottomRightCopy.BevelSize
735   Если (!bTopRightCornerCurveOut)
737     Обновляет TopRightCorner.Location.X операцией -= с BottomRightCopy.BevelSize
742 Записывает в TopLeftCorner.Location.X значение FMath::Min( TopLeftCorner.Location.X, Size2D.X / 2.f - CornerMinMargin - (bTopLeftCornerCurveOut ? 0 : TopLeftCopy.BevelSize) )
748 Записывает в TopLeftCopy.BevelSize значение FMath::Min3<float>( TopLeftCopy.BevelSize, Size2D.X / 2.f - CornerMinMargin - TopLeftCorner.Location.X, Size2D.Y / 2.f - CornerMinMargin )
754 Записывает в TopRightCorner.Location.X значение FMath::Max( TopRightCorner.Location.X, Size2D.X / 2.f + CornerMinMargin + (bTopRightCornerCurveOut ? 0 : TopRightCopy.BevelSize) )
760 Записывает в TopRightCopy.BevelSize значение FMath::Min3<float>( TopRightCopy.BevelSize, TopRightCorner.Location.X - Size2D.X / 2.f - CornerMinMargin, Size2D.Y / 2.f - CornerMinMargin )
766 Записывает в BottomLeftCorner.Location.X значение FMath::Min( BottomLeftCorner.Location.X, Size2D.X / 2.f - CornerMinMargin - (bBottomLeftCornerCurveOut ? 0 : BottomLeftCopy.BevelSize) )
772 Записывает в BottomLeftCopy.BevelSize значение FMath::Min3<float>( BottomLeftCopy.BevelSize, Size2D.X / 2.f - CornerMinMargin - BottomLeftCorner.Location.X, Size2D.Y / 2.f - CornerMinMargin )
778 Записывает в BottomRightCorner.Location.X значение FMath::Max( BottomRightCorner.Location.X, Size2D.X / 2.f + CornerMinMargin + (bBottomRightCornerCurveOut ? 0 : BottomRightCopy.BevelSize) )
784 Записывает в BottomRightCopy.BevelSize значение FMath::Min3<float>( BottomRightCopy.BevelSize, BottomRightCorner.Location.X - Size2D.X / 2.f - CornerMinMargin, Size2D.Y / 2.f - CornerMinMargin )
790 Объявляет — float LeftMin = FMath::Min( TopLeftCorner.Location.X - (bTopLeftCornerCurveOut ? TopLeftCopy.BevelSize : 0.f), BottomLeftCorner.Location.X - (bBottomLeftCornerCurveOut ? BottomLeftCopy.BevelSize : 0.f) );
795 Если (LeftMin > 0)
797   Обновляет TopLeftCorner.Location.X операцией -= с LeftMin
798   Обновляет BottomLeftCorner.Location.X операцией -= с LeftMin
801 Объявляет — float RightMax = FMath::Max( TopRightCorner.Location.X + (bTopRightCornerCurveOut ? TopRightCopy.BevelSize : 0.f), BottomRightCorner.Location.X + (bBottomRightCornerCurveOut ? BottomRightCopy.BevelSize : 0.f) );
806 Если (RightMax < Size2D.X)
808   Объявляет — float RightMod = Size2D.X - RightMax;
809   Обновляет TopRightCorner.Location.X операцией += с RightMod
810   Обновляет BottomRightCorner.Location.X операцией += с RightMod
813 Обновляет TopLeftCorner.Location операцией += с AnchorOffset
814 Обновляет TopRightCorner.Location операцией += с AnchorOffset
815 Обновляет BottomLeftCorner.Location операцией += с AnchorOffset
816 Обновляет BottomRightCorner.Location операцией += с AnchorOffset
818 Записывает в TopLeftCopy.CornerPositionCache значение TopLeftCorner.Location
819 Записывает в TopRightCopy.CornerPositionCache значение TopRightCorner.Location
820 Записывает в BottomLeftCopy.CornerPositionCache значение BottomLeftCorner.Location
821 Записывает в BottomRightCopy.CornerPositionCache значение BottomRightCorner.Location
823 Объявляет — const FAvaShapeCachedVertex2D TopLeftCornerRoundedInsetTop = TopLeftCorner + (TopLeftCopy.Type == EAvaShapeCornerType::CurveIn ? TopLeftCopy.BevelSize : MaxBevelSize * 0.01f) * PlusX;
828 Объявляет — const FAvaShapeCachedVertex2D TopLeftCornerRoundedInsetSide = TopLeftCorner + (BottomLeftCorner - TopLeftCorner).GetSafeNormal() * TopLeftCopy.BevelSize;
831 Объявляет — const FAvaShapeCachedVertex2D TopRightCornerRoundedInsetTop = TopRightCorner - (TopRightCopy.Type == EAvaShapeCornerType::CurveIn ? TopRightCopy.BevelSize : MaxBevelSize * 0.01f) * PlusX;
836 Объявляет — const FAvaShapeCachedVertex2D TopRightCornerRoundedInsetSide = TopRightCorner + (BottomRightCorner - TopRightCorner).GetSafeNormal() * TopRightCopy.BevelSize;
839 Объявляет — const FAvaShapeCachedVertex2D BottomLeftCornerRoundedInsetBottom = BottomLeftCorner + (BottomLeftCopy.Type == EAvaShapeCornerType::CurveIn ? BottomLeftCopy.BevelSize : MaxBevelSize * 0.01f) * PlusX;
844 Объявляет — const FAvaShapeCachedVertex2D BottomLeftCornerRoundedInsetSide = BottomLeftCorner + (TopLeftCorner - BottomLeftCorner).GetSafeNormal() * BottomLeftCopy.BevelSize;
847 Объявляет — const FAvaShapeCachedVertex2D BottomRightCornerRoundedInsetBottom = BottomRightCorner - (BottomRightCopy.Type == EAvaShapeCornerType::CurveIn ? BottomRightCopy.BevelSize : MaxBevelSize * 0.01f) * PlusX;
852 Объявляет — const FAvaShapeCachedVertex2D BottomRightCornerRoundedInsetSide = BottomRightCorner + (TopRightCorner - BottomRightCorner).GetSafeNormal() * BottomRightCopy.BevelSize;
855 Объявляет — const FAvaShapeCachedVertex2D Center = Size2D / 2.f + AnchorOffset;
858 Объявляет — TArray<FAvaShapeCachedVertex2D> LeftVerts;
859 Объявляет — TArray<FAvaShapeCachedVertex2D> RightVerts;
862 Если (!bTopLeftCornerRounded)
864   Вызывает LeftVerts.Add(TopLeftCorner)
866   Вызывает LocalSnapPoints.Add(FAvaSnapPoint::CreateLocalActorIndexedSnapPoint(EAvaAnchors::TopLeft, TopLeftCorner.Location - Size2D / 2.f, static_cast<int32>(EAvaShapeRectangleCornerTypeIndex::Point)))
869 Иначе
871   Вызывает LeftVerts.Add(TopLeftCornerRoundedInsetTop)
872   Вызывает LeftVerts.Add(TopLeftCornerRoundedInsetSide)
874   Вызывает LocalSnapPoints.Add(FAvaSnapPoint::CreateLocalActorIndexedSnapPoint(EAvaAnchors::TopLeft, TopLeftCornerRoundedInsetTop.Location - Size2D / 2.f, static_cast<int32>(EAvaShapeRectangleCornerTypeIndex::InsetVertical)))
876   Вызывает LocalSnapPoints.Add(FAvaSnapPoint::CreateLocalActorIndexedSnapPoint(EAvaAnchors::TopLeft, TopLeftCornerRoundedInsetSide.Location - Size2D / 2.f, static_cast<int32>(EAvaShapeRectangleCornerTypeIndex::InsetHorizontal)))
879   Если (bTopLeftCornerCurveOut)
881     Вызывает LocalSnapPoints.Add(FAvaSnapPoint::CreateLocalActorIndexedSnapPoint(EAvaAnchors::TopLeft, TopLeftCorner.Location - Size2D / 2.f - FVector2D(TopLeftCopy.BevelSize, 0.f), static_cast<int32>(EAvaShapeRectangleCornerTypeIndex::Point)))
886 Если (!bBottomLeftCornerRounded)
888   Вызывает LeftVerts.Add(BottomLeftCorner)
890   Вызывает LocalSnapPoints.Add(FAvaSnapPoint::CreateLocalActorIndexedSnapPoint(EAvaAnchors::BottomLeft, BottomLeftCorner.Location - Size2D / 2.f, static_cast<int32>(EAvaShapeRectangleCornerTypeIndex::Point)))
893 Иначе
895   Вызывает LeftVerts.Add(BottomLeftCornerRoundedInsetSide)
896   Вызывает LeftVerts.Add(BottomLeftCornerRoundedInsetBottom)
898   Вызывает LocalSnapPoints.Add(FAvaSnapPoint::CreateLocalActorIndexedSnapPoint(EAvaAnchors::BottomLeft, BottomLeftCornerRoundedInsetSide.Location - Size2D / 2.f, static_cast<int32>(EAvaShapeRectangleCornerTypeIndex::InsetHorizontal)))
900   Вызывает LocalSnapPoints.Add(FAvaSnapPoint::CreateLocalActorIndexedSnapPoint(EAvaAnchors::BottomLeft, BottomLeftCornerRoundedInsetBottom.Location - Size2D / 2.f, static_cast<int32>(EAvaShapeRectangleCornerTypeIndex::InsetVertical)))
903   Если (bTopLeftCornerCurveOut)
905     Вызывает LocalSnapPoints.Add(FAvaSnapPoint::CreateLocalActorIndexedSnapPoint(EAvaAnchors::BottomLeft, BottomLeftCorner.Location - Size2D / 2.f - FVector2D(TopLeftCopy.BevelSize, 0.f), static_cast<int32>(EAvaShapeRectangleCornerTypeIndex::Point)))
911 Если (!bTopRightCornerRounded)
913   Вызывает RightVerts.Add(TopRightCorner)
915   Вызывает LocalSnapPoints.Add(FAvaSnapPoint::CreateLocalActorIndexedSnapPoint(EAvaAnchors::TopRight, TopRightCorner.Location - Size2D / 2.f, static_cast<int32>(EAvaShapeRectangleCornerTypeIndex::Point)))
918 Иначе
920   Вызывает RightVerts.Add(TopRightCornerRoundedInsetTop)
921   Вызывает RightVerts.Add(TopRightCornerRoundedInsetSide)
923   Вызывает LocalSnapPoints.Add(FAvaSnapPoint::CreateLocalActorIndexedSnapPoint(EAvaAnchors::TopRight, TopRightCornerRoundedInsetTop.Location - Size2D / 2.f, static_cast<int32>(EAvaShapeRectangleCornerTypeIndex::InsetVertical)))
925   Вызывает LocalSnapPoints.Add(FAvaSnapPoint::CreateLocalActorIndexedSnapPoint(EAvaAnchors::TopRight, TopRightCornerRoundedInsetSide.Location - Size2D / 2.f, static_cast<int32>(EAvaShapeRectangleCornerTypeIndex::InsetHorizontal)))
928   Если (bTopRightCornerCurveOut)
930     Вызывает LocalSnapPoints.Add(FAvaSnapPoint::CreateLocalActorIndexedSnapPoint(EAvaAnchors::TopRight, TopRightCorner.Location - Size2D / 2.f + FVector2D(TopLeftCopy.BevelSize, 0.f), static_cast<int32>(EAvaShapeRectangleCornerTypeIndex::Point)))
935 Если (!bBottomRightCornerRounded)
937   Вызывает RightVerts.Add(BottomRightCorner)
939   Вызывает LocalSnapPoints.Add(FAvaSnapPoint::CreateLocalActorIndexedSnapPoint(EAvaAnchors::BottomRight, BottomRightCorner.Location - Size2D / 2.f, static_cast<int32>(EAvaShapeRectangleCornerTypeIndex::Point)))
942 Иначе
944   Вызывает RightVerts.Add(BottomRightCornerRoundedInsetSide)
945   Вызывает RightVerts.Add(BottomRightCornerRoundedInsetBottom)
947   Вызывает LocalSnapPoints.Add(FAvaSnapPoint::CreateLocalActorIndexedSnapPoint(EAvaAnchors::BottomRight, BottomRightCornerRoundedInsetSide.Location - Size2D / 2.f, static_cast<int32>(EAvaShapeRectangleCornerTypeIndex::InsetHorizontal)))
949   Вызывает LocalSnapPoints.Add(FAvaSnapPoint::CreateLocalActorIndexedSnapPoint(EAvaAnchors::BottomRight, BottomRightCornerRoundedInsetBottom.Location - Size2D / 2.f, static_cast<int32>(EAvaShapeRectangleCornerTypeIndex::InsetVertical)))
952   Если (bBottomRightCornerCurveOut)
954     Вызывает LocalSnapPoints.Add(FAvaSnapPoint::CreateLocalActorIndexedSnapPoint(EAvaAnchors::BottomRight, BottomRightCorner.Location - Size2D / 2.f + FVector2D(TopLeftCopy.BevelSize, 0.f), static_cast<int32>(EAvaShapeRectangleCornerTypeIndex::Point)))
959 Вызывает AddVertex(PrimaryMesh, Center)
960 Вызывает AddVertex(PrimaryMesh, RightVerts[0])
961 Вызывает AddVertex(PrimaryMesh, LeftVerts[0])
963 Цикл — for (int32 LeftIdx = 1; LeftIdx < LeftVerts.Num(); ++LeftIdx)
965   Вызывает AddVertex(PrimaryMesh, Center)
966   Вызывает AddVertex(PrimaryMesh, LeftVerts[LeftIdx - 1])
967   Вызывает AddVertex(PrimaryMesh, LeftVerts[LeftIdx])
970 Вызывает AddVertex(PrimaryMesh, Center)
971 Вызывает AddVertex(PrimaryMesh, LeftVerts.Last())
972 Вызывает AddVertex(PrimaryMesh, RightVerts.Last())
974 Цикл — for (int32 RightIdx = 1; RightIdx < RightVerts.Num(); ++RightIdx)
976   Вызывает AddVertex(PrimaryMesh, Center)
977   Вызывает AddVertex(PrimaryMesh, RightVerts[RightIdx])
978   Вызывает AddVertex(PrimaryMesh, RightVerts[RightIdx - 1])
982 Если (bTopLeftCornerRounded)
984   Объявляет — uint8 Subdivisions = TopLeftCopy.BevelSubdivisions;
986   Если (TopLeftCopy.Type == EAvaShapeCornerType::CurveIn)
988     Объявляет — FAvaShapeRoundedCornerMetrics CornerInfo = UAvaShapeRoundedPolygonDynamicMesh::CreateCornerInfo( TopLeftCornerRoundedInsetTop - TopRightCornerRoundedInsetTop, BottomLeftCornerRoundedInsetSide - TopLeftCornerRoundedInsetSide, TopLeftCorner, TopLeftCopy.BevelSize, Subdivisions, true );
997     Записывает в CornerInfo.Start значение TopLeftCornerRoundedInsetTop
998     Записывает в CornerInfo.End значение TopLeftCornerRoundedInsetSide
1000     Вызывает UAvaShapeRoundedPolygonDynamicMesh::CreateRoundedCorner(this, PrimaryMesh, TopLeftCorner, CornerInfo, true)
1003   Иначе
1003     Если (TopLeftCopy.Type == EAvaShapeCornerType::CurveOut)
1005       Объявляет — FAvaShapeRoundedCornerMetrics CornerInfo = UAvaShapeRoundedPolygonDynamicMesh::CreateCornerInfo( TopRightCornerRoundedInsetTop - TopLeftCornerRoundedInsetTop, BottomLeftCornerRoundedInsetSide - TopLeftCornerRoundedInsetSide, TopLeftCorner, TopLeftCopy.BevelSize, Subdivisions, false );
1014       Записывает в CornerInfo.End значение TopLeftCornerRoundedInsetSide
1015       Записывает в CornerInfo.VertexAnchor значение TopLeftCornerRoundedInsetTop
1017       Вызывает UAvaShapeRoundedPolygonDynamicMesh::CreateRoundedCorner(this, PrimaryMesh, TopLeftCorner, CornerInfo)
1021 Если (bTopRightCornerRounded)
1023   Объявляет — uint8 Subdivisions = TopRightCopy.BevelSubdivisions;
1025   Если (TopRightCopy.Type == EAvaShapeCornerType::CurveIn)
1027     Объявляет — FAvaShapeRoundedCornerMetrics CornerInfo = UAvaShapeRoundedPolygonDynamicMesh::CreateCornerInfo( TopRightCornerRoundedInsetTop - TopLeftCornerRoundedInsetTop, BottomRightCornerRoundedInsetSide - TopRightCornerRoundedInsetSide, TopRightCorner, TopRightCopy.BevelSize, Subdivisions, true );
1036     Записывает в CornerInfo.Start значение TopRightCornerRoundedInsetTop
1037     Записывает в CornerInfo.End значение TopRightCornerRoundedInsetSide
1039     Вызывает UAvaShapeRoundedPolygonDynamicMesh::CreateRoundedCorner(this, PrimaryMesh, TopRightCorner, CornerInfo, true)
1042   Иначе
1042     Если (TopRightCopy.Type == EAvaShapeCornerType::CurveOut)
1044       Объявляет — FAvaShapeRoundedCornerMetrics CornerInfo = UAvaShapeRoundedPolygonDynamicMesh::CreateCornerInfo( TopLeftCornerRoundedInsetTop - TopRightCornerRoundedInsetTop, BottomRightCornerRoundedInsetSide - TopRightCornerRoundedInsetSide, TopRightCorner, TopRightCopy.BevelSize, Subdivisions, false );
1053       Записывает в CornerInfo.End значение TopRightCornerRoundedInsetSide
1054       Записывает в CornerInfo.VertexAnchor значение TopRightCornerRoundedInsetTop
1056       Вызывает UAvaShapeRoundedPolygonDynamicMesh::CreateRoundedCorner(this, PrimaryMesh, TopRightCorner, CornerInfo)
1060 Если (bBottomLeftCornerRounded)
1062   Объявляет — uint8 Subdivisions = BottomLeftCopy.BevelSubdivisions;
1064   Если (BottomLeftCopy.Type == EAvaShapeCornerType::CurveIn)
1066     Объявляет — FAvaShapeRoundedCornerMetrics CornerInfo = UAvaShapeRoundedPolygonDynamicMesh::CreateCornerInfo( BottomLeftCornerRoundedInsetBottom - BottomRightCornerRoundedInsetBottom, TopLeftCornerRoundedInsetSide - BottomLeftCornerRoundedInsetSide, BottomLeftCorner, BottomLeftCopy.BevelSize, Subdivisions, true );
1075     Записывает в CornerInfo.Start значение BottomLeftCornerRoundedInsetBottom
1076     Записывает в CornerInfo.End значение BottomLeftCornerRoundedInsetSide
1078     Вызывает UAvaShapeRoundedPolygonDynamicMesh::CreateRoundedCorner(this, PrimaryMesh, BottomLeftCorner, CornerInfo, true)
1081   Иначе
1081     Если (BottomLeftCopy.Type == EAvaShapeCornerType::CurveOut)
1083       Объявляет — FAvaShapeRoundedCornerMetrics CornerInfo = UAvaShapeRoundedPolygonDynamicMesh::CreateCornerInfo( BottomRightCornerRoundedInsetBottom - BottomLeftCornerRoundedInsetBottom, TopLeftCornerRoundedInsetSide - BottomLeftCornerRoundedInsetSide, BottomLeftCorner, BottomLeftCopy.BevelSize, Subdivisions, false );
1092       Записывает в CornerInfo.End значение BottomLeftCornerRoundedInsetSide
1093       Записывает в CornerInfo.VertexAnchor значение BottomLeftCornerRoundedInsetBottom
1095       Вызывает UAvaShapeRoundedPolygonDynamicMesh::CreateRoundedCorner(this, PrimaryMesh, BottomLeftCorner, CornerInfo)
1099 Если (bBottomRightCornerRounded)
1101   Объявляет — uint8 Subdivisions = BottomRightCopy.BevelSubdivisions;
1103   Если (BottomRightCopy.Type == EAvaShapeCornerType::CurveIn)
1105     Объявляет — FAvaShapeRoundedCornerMetrics CornerInfo = UAvaShapeRoundedPolygonDynamicMesh::CreateCornerInfo( BottomRightCornerRoundedInsetBottom - BottomLeftCornerRoundedInsetBottom, TopRightCornerRoundedInsetSide - BottomRightCornerRoundedInsetSide, BottomRightCorner, BottomRightCopy.BevelSize, Subdivisions, true );
1114     Записывает в CornerInfo.Start значение BottomRightCornerRoundedInsetBottom
1115     Записывает в CornerInfo.End значение BottomRightCornerRoundedInsetSide
1117     Вызывает UAvaShapeRoundedPolygonDynamicMesh::CreateRoundedCorner(this, PrimaryMesh, BottomRightCorner, CornerInfo, true)
1120   Иначе
1120     Если (BottomRightCopy.Type == EAvaShapeCornerType::CurveOut)
1122       Объявляет — FAvaShapeRoundedCornerMetrics CornerInfo = UAvaShapeRoundedPolygonDynamicMesh::CreateCornerInfo( BottomLeftCornerRoundedInsetBottom - BottomRightCornerRoundedInsetBottom, TopRightCornerRoundedInsetSide - BottomRightCornerRoundedInsetSide, BottomRightCorner, BottomRightCopy.BevelSize, Subdivisions, false );
1131       Записывает в CornerInfo.End значение BottomRightCornerRoundedInsetSide
1132       Записывает в CornerInfo.VertexAnchor значение BottomRightCornerRoundedInsetBottom
1134       Вызывает UAvaShapeRoundedPolygonDynamicMesh::CreateRoundedCorner(this, PrimaryMesh, BottomRightCorner, CornerInfo)
1138 Возвращает true
```

<a id="sym-846904"></a>

## UAvaShapeRectangleDynamicMesh::PostEditChangeProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeRectangleDynMesh.cpp, строка 1142 · function

```
void UAvaShapeRectangleDynamicMesh::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 1142–1244

```
1144 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
1146 Объявляет — const FName MemberName = PropertyChangedEvent.GetMemberPropertyName();
1147 Объявляет — const FName PropertyName = PropertyChangedEvent.GetPropertyName();
1149 Объявляет — static const FName HorizontalAlignmentName = GET_MEMBER_NAME_CHECKED(UAvaShapeRectangleDynamicMesh, HorizontalAlignment);
1150 Объявляет — static const FName VerticalAlignmentName = GET_MEMBER_NAME_CHECKED(UAvaShapeRectangleDynamicMesh, VerticalAlignment);
1151 Объявляет — static const FName LeftSlantName = GET_MEMBER_NAME_CHECKED(UAvaShapeRectangleDynamicMesh, LeftSlant);
1152 Объявляет — static const FName RightSlantName = GET_MEMBER_NAME_CHECKED(UAvaShapeRectangleDynamicMesh, RightSlant);
1153 Объявляет — static const FName GlobalBevelSizeName = GET_MEMBER_NAME_CHECKED(UAvaShapeRectangleDynamicMesh, GlobalBevelSize);
1154 Объявляет — static const FName GlobalBevelSubdivisionsName = GET_MEMBER_NAME_CHECKED(UAvaShapeRectangleDynamicMesh, GlobalBevelSubdivisions);
1155 Объявляет — static const FName TopLeftName = GET_MEMBER_NAME_CHECKED(UAvaShapeRectangleDynamicMesh, TopLeft);
1156 Объявляет — static const FName BottomLeftName = GET_MEMBER_NAME_CHECKED(UAvaShapeRectangleDynamicMesh, BottomLeft);
1157 Объявляет — static const FName TopRightName = GET_MEMBER_NAME_CHECKED(UAvaShapeRectangleDynamicMesh, TopRight);
1158 Объявляет — static const FName BottomRightName = GET_MEMBER_NAME_CHECKED(UAvaShapeRectangleDynamicMesh, BottomRight);
1159 Объявляет — static const FName CornerTypeName = GET_MEMBER_NAME_CHECKED(FAvaShapeRectangleCornerSettings, Type);
1160 Объявляет — static const FName BevelSizeName = GET_MEMBER_NAME_CHECKED(FAvaShapeRectangleCornerSettings, BevelSize);
1161 Объявляет — static const FName BevelSubdivisionsName = GET_MEMBER_NAME_CHECKED(FAvaShapeRectangleCornerSettings, BevelSubdivisions);
1163 Если (MemberName == HorizontalAlignmentName || MemberName == VerticalAlignmentName)
1166   Вызывает OnAlignmentChanged()
1168 Иначе
1168   Если (MemberName == LeftSlantName)
1170     Вызывает OnLeftSlantChanged()
1172   Иначе
1172     Если (MemberName == RightSlantName)
1174       Вызывает OnRightSlantChanged()
1176     Иначе
1176       Если (MemberName == GlobalBevelSizeName)
1178         Вызывает OnGlobalBevelSizeChanged()
1180       Иначе
1180         Если (MemberName == GlobalBevelSubdivisionsName)
1182           Вызывает OnGlobalBevelSubdivisionsChanged()
1184         Иначе
1184           Если (MemberName == TopLeftName && PropertyName == CornerTypeName)
1187             Вызывает OnTopLeftCornerTypeChanged()
1189           Иначе
1189             Если (MemberName == TopLeftName && PropertyName == BevelSizeName)
1192               Вызывает OnTopLeftBevelSizeChanged()
1194             Иначе
1194               Если (MemberName == TopLeftName && PropertyName == BevelSubdivisionsName)
1197                 Вызывает OnTopLeftBevelSubdivisionsChanged()
1199               Иначе
1199                 Если (MemberName == TopRightName && PropertyName == CornerTypeName)
1202                   Вызывает OnTopRightCornerTypeChanged()
1204                 Иначе
1204                   Если (MemberName == TopRightName && PropertyName == BevelSizeName)
1207                     Вызывает OnTopRightBevelSizeChanged()
1209                   Иначе
1209                     Если (MemberName == TopRightName && PropertyName == BevelSubdivisionsName)
1212                       Вызывает OnTopRightBevelSubdivisionsChanged()
1214                     Иначе
1214                       Если (MemberName == BottomLeftName && PropertyName == CornerTypeName)
1217                         Вызывает OnBottomLeftCornerTypeChanged()
1219                       Иначе
1219                         Если (MemberName == BottomLeftName && PropertyName == BevelSizeName)
1222                           Вызывает OnBottomLeftBevelSizeChanged()
1224                         Иначе
1224                           Если (MemberName == BottomLeftName && PropertyName == BevelSubdivisionsName)
1227                             Вызывает OnBottomLeftBevelSubdivisionsChanged()
1229                           Иначе
1229                             Если (MemberName == BottomRightName && PropertyName == CornerTypeName)
1232                               Вызывает OnBottomRightCornerTypeChanged()
1234                             Иначе
1234                               Если (MemberName == BottomRightName && PropertyName == BevelSubdivisionsName)
1237                                 Вызывает OnBottomRightBevelSubdivisionsChanged()
1239                               Иначе
1239                                 Если (MemberName == BottomRightName && PropertyName == BevelSizeName)
1242                                   Вызывает OnBottomRightBevelSizeChanged()
```

<a id="sym-846905"></a>

## UAvaShapeRectangleDynamicMesh::OnSizeChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeRectangleDynMesh.cpp, строка 1247 · function

```
void UAvaShapeRectangleDynamicMesh::OnSizeChanged()
```

AST · строки 1247–1261

```
1249 Вызывает Super::OnSizeChanged()
1252 Если (TopLeft.IsBeveled() || TopRight.IsBeveled() || BottomLeft.IsBeveled() || BottomRight.IsBeveled() || LeftSlant != 0.f || RightSlant != 0.f)
1259   Вызывает MarkAllMeshesDirty()
```

<a id="sym-846906"></a>

## UAvaShapeRectangleDynamicMesh::CanUpdateMeshInAnyThread

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeRectangleDynMesh.cpp, строка 1263 · function

```
bool UAvaShapeRectangleDynamicMesh::CanUpdateMeshInAnyThread() const
```

AST · строки 1263–1266

```
1265 Возвращает GetClass() == UAvaShapeRectangleDynamicMesh::StaticClass()
```

<a id="sym-846907"></a>

## UAvaShapeRectangleDynamicMesh::CreateMesh

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeRectangleDynMesh.cpp, строка 1268 · function

```
bool UAvaShapeRectangleDynamicMesh::CreateMesh(FAvaShapeMesh & InMesh)
```

AST · строки 1268–1276

```
1270 Если (InMesh.GetMeshIndex() == MESH_INDEX_PRIMARY)
1272   Вызывает GenerateBaseMeshSections(InMesh)
1275 Возвращает Super::CreateMesh(InMesh)
```

<a id="sym-846908"></a>

## UAvaShapeRingDynamicMesh::SetNumSides

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeRingDynMesh.cpp, строка 7 · function

```
void UAvaShapeRingDynamicMesh::SetNumSides(uint8 InNumSides)
```

AST · строки 7–17

```
9 Записывает в InNumSides значение FMath::Clamp(InNumSides, UAvaShapeRingDynamicMesh::MinNumSides, UAvaShapeRingDynamicMesh::MaxNumSides)
10 Если (NumSides == InNumSides)
12   Завершает вызов без значения
15 Записывает в NumSides значение InNumSides
16 Вызывает OnNumSidesChanged()
```

<a id="sym-846909"></a>

## UAvaShapeRingDynamicMesh::SetInnerSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeRingDynMesh.cpp, строка 19 · function

```
void UAvaShapeRingDynamicMesh::SetInnerSize(float InInnerSize)
```

AST · строки 19–29

```
21 Записывает в InInnerSize значение FMath::Clamp(InInnerSize, 0.f, 1.f)
22 Если (FMath::IsNearlyEqual(InnerSize, InInnerSize))
24   Завершает вызов без значения
27 Записывает в InnerSize значение InInnerSize
28 Вызывает OnInnerSizeChanged()
```

<a id="sym-846910"></a>

## UAvaShapeRingDynamicMesh::SetAngleDegree

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeRingDynMesh.cpp, строка 31 · function

```
void UAvaShapeRingDynamicMesh::SetAngleDegree(float InDegree)
```

AST · строки 31–41

```
33 Записывает в InDegree значение FMath::Clamp(InDegree, 0.f, 360.f)
34 Если (FMath::IsNearlyEqual(AngleDegree, InDegree))
36   Завершает вызов без значения
39 Записывает в AngleDegree значение InDegree
40 Вызывает OnAngleDegreeChanged()
```

<a id="sym-846911"></a>

## UAvaShapeRingDynamicMesh::SetStartDegree

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeRingDynMesh.cpp, строка 43 · function

```
void UAvaShapeRingDynamicMesh::SetStartDegree(float InDegree)
```

AST · строки 43–53

```
45 Записывает в InDegree значение FMath::Clamp(InDegree, 0.f, 360.f)
46 Если (FMath::IsNearlyEqual(StartDegree, InDegree))
48   Завершает вызов без значения
51 Записывает в StartDegree значение InDegree
52 Вызывает OnStartDegreeChanged()
```

<a id="sym-846912"></a>

## UAvaShapeRingDynamicMesh::PostEditChangeProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeRingDynMesh.cpp, строка 56 · function

```
void UAvaShapeRingDynamicMesh::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 56–81

```
58 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
60 Объявляет — static FName NumSidesName = GET_MEMBER_NAME_CHECKED(UAvaShapeRingDynamicMesh, NumSides);
61 Объявляет — static FName InnerSizeName = GET_MEMBER_NAME_CHECKED(UAvaShapeRingDynamicMesh, InnerSize);
62 Объявляет — static FName StartDegreeName = GET_MEMBER_NAME_CHECKED(UAvaShapeRingDynamicMesh, StartDegree);
63 Объявляет — static FName AngleDegreeName = GET_MEMBER_NAME_CHECKED(UAvaShapeRingDynamicMesh, AngleDegree);
65 Если (PropertyChangedEvent.MemberProperty->GetFName() == NumSidesName)
67   Вызывает OnNumSidesChanged()
69 Иначе
69   Если (PropertyChangedEvent.MemberProperty->GetFName() == InnerSizeName)
71     Вызывает OnInnerSizeChanged()
73   Иначе
73     Если (PropertyChangedEvent.MemberProperty->GetFName() == StartDegreeName)
75       Вызывает OnStartDegreeChanged()
77     Иначе
77       Если (PropertyChangedEvent.MemberProperty->GetFName() == AngleDegreeName)
79         Вызывает OnAngleDegreeChanged()
```

<a id="sym-846913"></a>

## UAvaShapeRingDynamicMesh::OnNumSidesChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeRingDynMesh.cpp, строка 84 · function

```
void UAvaShapeRingDynamicMesh::OnNumSidesChanged()
```

AST · строки 84–88

```
86 Записывает в NumSides значение FMath::Clamp(NumSides, UAvaShapeRingDynamicMesh::MinNumSides, UAvaShapeRingDynamicMesh::MaxNumSides)
87 Вызывает MarkAllMeshesDirty()
```

<a id="sym-846914"></a>

## UAvaShapeRingDynamicMesh::OnInnerSizeChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeRingDynMesh.cpp, строка 90 · function

```
void UAvaShapeRingDynamicMesh::OnInnerSizeChanged()
```

Передаёт управление MarkAllMeshesDirty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 90–93

```
92 Вызывает MarkAllMeshesDirty()
```

<a id="sym-846915"></a>

## UAvaShapeRingDynamicMesh::OnAngleDegreeChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeRingDynMesh.cpp, строка 95 · function

```
void UAvaShapeRingDynamicMesh::OnAngleDegreeChanged()
```

Передаёт управление MarkAllMeshesDirty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 95–98

```
97 Вызывает MarkAllMeshesDirty()
```

<a id="sym-846916"></a>

## UAvaShapeRingDynamicMesh::OnStartDegreeChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeRingDynMesh.cpp, строка 100 · function

```
void UAvaShapeRingDynamicMesh::OnStartDegreeChanged()
```

Передаёт управление MarkAllMeshesDirty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 100–103

```
102 Вызывает MarkAllMeshesDirty()
```

<a id="sym-846917"></a>

## UAvaShapeRingDynamicMesh::IsMeshVisible

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeRingDynMesh.cpp, строка 105 · function

```
bool UAvaShapeRingDynamicMesh::IsMeshVisible(int32 MeshIndex)
```

AST · строки 105–114

```
107 Выбор ветви — switch (MeshIndex)
109   Ветка MESH_INDEX_PRIMARY
110     Возвращает AngleDegree > UE_KINDA_SMALL_NUMBER && InnerSize < (1.f - UE_KINDA_SMALL_NUMBER)
111   Ветка default
112     Возвращает true
```

<a id="sym-846918"></a>

## UAvaShapeRingDynamicMesh::CreateMesh

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeRingDynMesh.cpp, строка 116 · function

```
bool UAvaShapeRingDynamicMesh::CreateMesh(FAvaShapeMesh & InMesh)
```

AST · строки 116–152

```
118 Если (InMesh.GetMeshIndex() == MESH_INDEX_PRIMARY)
120   Объявляет — const FVector2D OffsetBaseOuter = FVector2D(0.f, Size2D.Y / 2.f).GetRotated(StartDegree);
121   Объявляет — const FVector2D OffsetBaseInner = FVector2D(0.f, Size2D.Y * InnerSize / 2.f).GetRotated(StartDegree);
122   Объявляет — const FVector2D Scale(Size2D.X / Size2D.Y, 1.f);
123   Объявляет — const float SideAngle = AngleDegree / NumSides;
125   Объявляет — int32 PreviousOuterIndex = CacheVertex(InMesh, OffsetBaseOuter * Scale);
126   Объявляет — int32 PreviousInnerIndex = CacheVertex(InMesh, OffsetBaseInner * Scale);
128   Цикл — for (uint8 SideIdx = 1; SideIdx <= NumSides; ++SideIdx)
130     Объявляет — const float CurrentAngle = SideAngle * SideIdx;
132     Объявляет — FVector2D NextOuterVertex = OffsetBaseOuter.GetRotated(CurrentAngle) * Scale;
133     Объявляет — int32 NextOuterIndex = CacheVertex(InMesh, NextOuterVertex);
135     Объявляет — FVector2D NextInnerVertex = OffsetBaseInner.GetRotated(CurrentAngle) * Scale;
136     Объявляет — int32 NextInnerIndex = CacheVertex(InMesh, NextInnerVertex);
138     Вызывает AddVertex(InMesh, PreviousInnerIndex)
139     Вызывает AddVertex(InMesh, PreviousOuterIndex)
140     Вызывает AddVertex(InMesh, NextOuterIndex)
142     Вызывает AddVertex(InMesh, PreviousInnerIndex)
143     Вызывает AddVertex(InMesh, NextOuterIndex)
144     Вызывает AddVertex(InMesh, NextInnerIndex)
146     Записывает в PreviousOuterIndex значение NextOuterIndex
147     Записывает в PreviousInnerIndex значение NextInnerIndex
151 Возвращает Super::CreateMesh(InMesh)
```

<a id="sym-846919"></a>

## UAvaShapeRingDynamicMesh::CanUpdateMeshInAnyThread

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeRingDynMesh.cpp, строка 154 · function

```
bool UAvaShapeRingDynamicMesh::CanUpdateMeshInAnyThread() const
```

AST · строки 154–157

```
156 Возвращает GetClass() == UAvaShapeRingDynamicMesh::StaticClass()
```

<a id="sym-846920"></a>

## UAvaShapeRoundedPolygonDynamicMesh::SetBevelSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeRoundedPolygonDynMesh.cpp, строка 8 · function

```
void UAvaShapeRoundedPolygonDynamicMesh::SetBevelSize(float InBevelSize)
```

AST · строки 8–22

```
10 Если (BevelSize == InBevelSize)
12   Завершает вызов без значения
15 Если (InBevelSize < 0.f || InBevelSize >= FMath::Min(Size2D.X, Size2D.Y))
17   Завершает вызов без значения
20 Записывает в BevelSize значение InBevelSize
21 Вызывает OnRoundedRadiusChanged()
```

<a id="sym-846921"></a>

## UAvaShapeRoundedPolygonDynamicMesh::SetBevelSubdivisions

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeRoundedPolygonDynMesh.cpp, строка 24 · function

```
void UAvaShapeRoundedPolygonDynamicMesh::SetBevelSubdivisions(uint8 InBevelSubdivisions)
```

AST · строки 24–38

```
26 Если (BevelSubdivisions == InBevelSubdivisions)
28   Завершает вызов без значения
31 Если (InBevelSubdivisions > UAvaShapeDynamicMeshBase::MaxSubdivisions)
33   Завершает вызов без значения
36 Записывает в BevelSubdivisions значение InBevelSubdivisions
37 Вызывает OnBevelSubdivisionsChanged()
```

<a id="sym-846922"></a>

## UAvaShapeRoundedPolygonDynamicMesh::OnRoundedRadiusChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeRoundedPolygonDynMesh.cpp, строка 40 · function

```
void UAvaShapeRoundedPolygonDynamicMesh::OnRoundedRadiusChanged()
```

AST · строки 40–48

```
42 Если (BevelSize > 0.f && BevelSubdivisions == 0)
44   Записывает в BevelSubdivisions значение UAvaShapeDynamicMeshBase::DefaultSubdivisions
47 Вызывает MarkAllMeshesDirty()
```

<a id="sym-846923"></a>

## UAvaShapeRoundedPolygonDynamicMesh::OnBevelSubdivisionsChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeRoundedPolygonDynMesh.cpp, строка 50 · function

```
void UAvaShapeRoundedPolygonDynamicMesh::OnBevelSubdivisionsChanged()
```

AST · строки 50–58

```
52 Если (BevelSubdivisions > 0 && BevelSize == 0.f)
54   Записывает в BevelSize значение 10.f
57 Вызывает MarkAllMeshesDirty()
```

<a id="sym-846924"></a>

## UAvaShapeRoundedPolygonDynamicMesh::PostEditChangeProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeRoundedPolygonDynMesh.cpp, строка 61 · function

```
void UAvaShapeRoundedPolygonDynamicMesh::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 61–78

```
63 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
65 Объявляет — const FName MemberName = PropertyChangedEvent.GetMemberPropertyName();
67 Объявляет — static const FName BevelSizeName = GET_MEMBER_NAME_CHECKED(UAvaShapeRoundedPolygonDynamicMesh, BevelSize);
68 Объявляет — static const FName BevelSubdivisionsName = GET_MEMBER_NAME_CHECKED(UAvaShapeRoundedPolygonDynamicMesh, BevelSubdivisions);
70 Если (MemberName == BevelSizeName)
72   Вызывает OnRoundedRadiusChanged()
74 Иначе
74   Если (MemberName == BevelSubdivisionsName)
76     Вызывает OnBevelSubdivisionsChanged()
```

<a id="sym-846925"></a>

## UAvaShapeRoundedPolygonDynamicMesh::OnSizeChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeRoundedPolygonDynMesh.cpp, строка 81 · function

```
void UAvaShapeRoundedPolygonDynamicMesh::OnSizeChanged()
```

AST · строки 81–90

```
83 Вызывает Super::OnSizeChanged()
86 Если (BevelSize > 0.f && BevelSubdivisions > 0)
88   Вызывает MarkAllMeshesDirty()
```

<a id="sym-846926"></a>

## UAvaShapeRoundedPolygonDynamicMesh::CreateMesh

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeRoundedPolygonDynMesh.cpp, строка 92 · function

```
bool UAvaShapeRoundedPolygonDynamicMesh::CreateMesh(FAvaShapeMesh & InMesh)
```

AST · строки 92–340

```
94 Если (InMesh.GetMeshIndex() == MESH_INDEX_PRIMARY)
96   Объявляет — TArray<FVector2D> Vertices;
97   Вызывает GenerateBorderVertices(Vertices)
98   Объявляет — int32 VertexCount = Vertices.Num();
100   Объявляет — auto CycleIndex = [&](int32 VertexIdx)->int32 { while (VertexIdx < 0) { VertexIdx += VertexCount; } if (VertexIdx >= VertexCount) { VertexIdx %= VertexCount; } return VertexIdx; };
115   Если (VertexCount == 0)
117     Возвращает false
120   Объявляет — FVector2D VMin = Vertices[0];
121   Объявляет — FVector2D VMax = VMin;
122   Объявляет — FAvaShapeCachedVertex2D Center = FVector2D::ZeroVector;
124   Перебор — for (FVector2D& Vertex : Vertices)
126     Записывает в VMin.X значение FMath::Min(VMin.X, Vertex.X)
127     Записывает в VMax.X значение FMath::Max(VMax.X, Vertex.X)
128     Записывает в VMin.Y значение FMath::Min(VMin.Y, Vertex.Y)
129     Записывает в VMax.Y значение FMath::Max(VMax.Y, Vertex.Y)
130     Обновляет Center.Location операцией += с Vertex / Vertices.Num()
133   Объявляет — FVector2D VRange = VMax - VMin;
134   Объявляет — FVector2D VScale = Size2D / VRange;
135   Объявляет — double MinScale = FMath::Min(VScale.X, VScale.Y);
137   Объявляет — auto MapDouble = [MinScale](double& InOutValue, double InMin, double InMax, double InSize, double InRange) { const double HalfSize = 0.5 * InSize; const double HalfRange = 0.5 * InRange * MinScale; InOutValue = FMath::GetMappedRangeValueUnclamped(FVector2D(InMin, InMax) , FVector2D(HalfSize - HalfRange, HalfSize + HalfRange) , InOutValue); };
147   Объявляет — auto MapAxis = [this, &VMin, &VMax, &VRange, &MapDouble](FVector2D& InOutVector) { MapDouble(InOutVector.X, VMin.X, VMax.X, Size2D.X, VRange.X); MapDouble(InOutVector.Y, VMin.Y, VMax.Y, Size2D.Y, VRange.Y); };
154   Цикл — for (int32 VertexIdx = 0; VertexIdx < Vertices.Num(); ++VertexIdx)
156     Вызывает MapAxis(Vertices[VertexIdx])
157     Вызывает LocalSnapPoints.Add(FAvaSnapPoint::CreateLocalActorCustomSnapPoint(Vertices[VertexIdx] - Size2D / 2.0, VertexIdx))
160   Вызывает MapAxis(Center.Location)
162   Если (BevelSize == 0 || BevelSubdivisions == 0)
164     Объявляет — TArray<FAvaShapeCachedVertex2D> CachedVertices;
166     Цикл — for (int32 VertexIdx = 0; VertexIdx < Vertices.Num(); ++VertexIdx)
167       Вызывает CachedVertices.Add(Vertices[VertexIdx])
170     Если (UseCenteredVertex())
172       Цикл — for (int32 VertexIdx = 0; VertexIdx < VertexCount; ++VertexIdx)
174         Вызывает AddVertex(InMesh, Center)
175         Вызывает AddVertexRaw(InMesh, CachedVertices[CycleIndex(VertexIdx + 1)])
176         Вызывает AddVertexRaw(InMesh, CachedVertices[VertexIdx])
180     Иначе
182       Цикл — for (int32 VertexIdx = 0; VertexIdx < (VertexCount - 2); ++VertexIdx)
184         Вызывает AddVertex(InMesh, CachedVertices[0])
185         Вызывает AddVertexRaw(InMesh, CachedVertices[CycleIndex(VertexIdx + 2)])
186         Вызывает AddVertexRaw(InMesh, CachedVertices[CycleIndex(VertexIdx + 1)])
190     Возвращает true
194   Объявляет — TArray<FAvaShapeRoundedCornerMetrics> CornerInfos;
196   Цикл — for (int32 VertexIdx = 0; VertexIdx < Vertices.Num(); ++VertexIdx)
198     Объявляет — FVector2D LineIn = Vertices[VertexIdx] - Vertices[CycleIndex(VertexIdx - 1)];
199     Объявляет — FVector2D LineOut = Vertices[CycleIndex(VertexIdx + 1)] - Vertices[VertexIdx];
200     Объявляет — float MaxRadius = FMath::Min(BevelSize, FMath::Min(LineIn.Size() / 2.f, LineOut.Size() / 2.f));
201     Объявляет — FVector2D Start = Vertices[VertexIdx] - (LineIn.GetSafeNormal() * MaxRadius);
202     Объявляет — FVector2D End = Vertices[VertexIdx] + (LineOut.GetSafeNormal() * MaxRadius);
203     Объявляет — FVector2D MidPoint = (Start + End) / 2.f;
204     Объявляет — bool bConvex = (Center - MidPoint).SizeSquared() <= (Center - Vertices[VertexIdx]).SizeSquared();
206     Объявляет — FAvaShapeRoundedCornerMetrics NewCornerInfo = CreateCornerInfo(LineIn, LineOut, Vertices[VertexIdx], MaxRadius, BevelSubdivisions, bConvex);
209     Вызывает CornerInfos.Add(NewCornerInfo)
211     Вызывает LocalSnapPoints.Add(FAvaSnapPoint::CreateLocalActorCustomSnapPoint(Start - Size2D / 2.f, VertexIdx + Vertices.Num()))
212     Вызывает LocalSnapPoints.Add(FAvaSnapPoint::CreateLocalActorCustomSnapPoint(End - Size2D / 2.f, VertexIdx + Vertices.Num() * 2))
216   Если (UseCenteredVertex())
218     Цикл — for (int32 VertexIdx = 0; VertexIdx < Vertices.Num(); ++VertexIdx)
220       Объявляет — FAvaShapeCachedVertex2D ThisStart = (CornerInfos[VertexIdx].Angle > 0 ? CornerInfos[VertexIdx].Start : CornerInfos[VertexIdx].VertexAnchor );
225       Объявляет — FAvaShapeCachedVertex2D ThisEnd = (CornerInfos[VertexIdx].Angle > 0 ? CornerInfos[VertexIdx].End : CornerInfos[VertexIdx].VertexAnchor );
230       Объявляет — FAvaShapeCachedVertex2D NextStart = (CornerInfos[CycleIndex(VertexIdx + 1)].Angle > 0 ? CornerInfos[CycleIndex(VertexIdx + 1)].Start : CornerInfos[CycleIndex(VertexIdx + 1)].VertexAnchor );
235       Если (CornerInfos[VertexIdx].Angle > 0.f)
237         Вызывает AddVertex(InMesh, Center)
238         Вызывает AddVertex(InMesh, CornerInfos[VertexIdx].VertexAnchor)
239         Вызывает AddVertex(InMesh, ThisStart)
241         Вызывает AddVertex(InMesh, Center)
242         Вызывает AddVertex(InMesh, ThisEnd)
243         Вызывает AddVertex(InMesh, CornerInfos[VertexIdx].VertexAnchor)
245         Вызывает AddVertex(InMesh, Center)
246         Вызывает AddVertex(InMesh, NextStart)
247         Вызывает AddVertex(InMesh, ThisEnd)
250       Иначе
250         Если (NextStart != ThisEnd)
252           Вызывает AddVertex(InMesh, Center)
253           Вызывает AddVertex(InMesh, NextStart)
254           Вызывает AddVertex(InMesh, ThisEnd)
259   Иначе
261     Объявляет — FAvaShapeCachedVertex2D Start = (CornerInfos[0].Angle > 0 ? CornerInfos[0].Start : CornerInfos[0].VertexAnchor);
263     Цикл — for (int32 VertexIdx = 0; VertexIdx < Vertices.Num(); ++VertexIdx)
266       Если (CornerInfos[VertexIdx].Angle == 0.f && CornerInfos[CycleIndex(VertexIdx + 1)].Angle == 0.f)
268         Вызывает AddVertex(InMesh, CornerInfos[0].VertexAnchor)
269         Вызывает AddVertex(InMesh, CornerInfos[CycleIndex(VertexIdx + 2)].VertexAnchor)
270         Вызывает AddVertex(InMesh, CornerInfos[CycleIndex(VertexIdx + 1)].VertexAnchor)
272         Если (VertexIdx == (Vertices.Num() - 2))
274           Выходит из ближайшего цикла или switch — break;
277         Переходит к следующей итерации — continue;
281       Если (CornerInfos[VertexIdx].Angle > 0.f)
283         Объявляет — FAvaShapeCachedVertex2D ThisStart = (CornerInfos[VertexIdx].Angle > 0 ? CornerInfos[VertexIdx].Start : CornerInfos[VertexIdx].VertexAnchor );
288         Объявляет — FAvaShapeCachedVertex2D ThisEnd = (CornerInfos[VertexIdx].Angle > 0 ? CornerInfos[VertexIdx].End : CornerInfos[VertexIdx].VertexAnchor );
293         Объявляет — FAvaShapeCachedVertex2D NextStart = (CornerInfos[CycleIndex(VertexIdx + 1)].Angle > 0 ? CornerInfos[CycleIndex(VertexIdx + 1)].Start : CornerInfos[CycleIndex(VertexIdx + 1)].VertexAnchor );
298         Если (VertexIdx == 0)
300           Вызывает AddVertex(InMesh, Start)
301           Вызывает AddVertex(InMesh, ThisEnd)
302           Вызывает AddVertex(InMesh, CornerInfos[VertexIdx].VertexAnchor)
305         Иначе
307           Вызывает AddVertex(InMesh, Start)
308           Вызывает AddVertex(InMesh, CornerInfos[VertexIdx].VertexAnchor)
309           Вызывает AddVertex(InMesh, ThisStart)
312           Если (CornerInfos[0].Start != CornerInfos[VertexIdx].End)
314             Вызывает AddVertex(InMesh, Start)
315             Вызывает AddVertex(InMesh, ThisEnd)
316             Вызывает AddVertex(InMesh, CornerInfos[VertexIdx].VertexAnchor)
321         Если (NextStart != ThisEnd && Start != NextStart)
323           Вызывает AddVertex(InMesh, Start)
324           Вызывает AddVertex(InMesh, NextStart)
325           Вызывает AddVertex(InMesh, ThisEnd)
332   Цикл — for (int32 VertexIdx = 0; VertexIdx < Vertices.Num(); ++VertexIdx)
334     Вызывает CreateRoundedCorner(this, InMesh, Vertices[VertexIdx], CornerInfos[VertexIdx], false)
339 Возвращает Super::CreateMesh(InMesh)
```

<a id="sym-846927"></a>

## UAvaShapeRoundedPolygonDynamicMesh::CreateMesh::__anon3ac428490102

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeRoundedPolygonDynMesh.cpp, строка 101 · function

```
int32 UAvaShapeRoundedPolygonDynamicMesh::CreateMesh::__anon3ac428490102(int32 VertexIdx)
```

Лямбда AST · строки 101–113

```
100 Захват лямбды — [&]
102 Цикл с условием — while (VertexIdx < 0)
104   Обновляет VertexIdx операцией += с VertexCount
107 Если (VertexIdx >= VertexCount)
109   Обновляет VertexIdx операцией %= с VertexCount
112 Возвращает VertexIdx
```

<a id="sym-846928"></a>

## UAvaShapeRoundedPolygonDynamicMesh::CreateMesh::__anon3ac428490202

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeRoundedPolygonDynMesh.cpp, строка 138 · function

```
UAvaShapeRoundedPolygonDynamicMesh::CreateMesh::__anon3ac428490202(double& InOutValue, double InMin, double InMax, double InSize, double InRange)
```

Лямбда AST · строки 138–145

```
137 Захват лямбды — [MinScale]
139 Объявляет — const double HalfSize = 0.5 * InSize;
140 Объявляет — const double HalfRange = 0.5 * InRange * MinScale;
142 Записывает в InOutValue значение FMath::GetMappedRangeValueUnclamped(FVector2D(InMin, InMax) , FVector2D(HalfSize - HalfRange, HalfSize + HalfRange) , InOutValue)
```

<a id="sym-846929"></a>

## UAvaShapeRoundedPolygonDynamicMesh::CreateMesh::__anon3ac428490302

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeRoundedPolygonDynMesh.cpp, строка 148 · function

```
UAvaShapeRoundedPolygonDynamicMesh::CreateMesh::__anon3ac428490302(FVector2D& InOutVector)
```

Лямбда AST · строки 148–151

```
147 Захват лямбды — [this, &VMin, &VMax, &VRange, &MapDouble]
149 Вызывает MapDouble(InOutVector.X, VMin.X, VMax.X, Size2D.X, VRange.X)
150 Вызывает MapDouble(InOutVector.Y, VMin.Y, VMax.Y, Size2D.Y, VRange.Y)
```

<a id="sym-846930"></a>

## UAvaShapeRoundedPolygonDynamicMesh::CreateCornerInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeRoundedPolygonDynMesh.cpp, строка 342 · function

```
FAvaShapeRoundedCornerMetrics UAvaShapeRoundedPolygonDynamicMesh::CreateCornerInfo(const FVector2D & LineIn,const FVector2D LineOut,const FVector2D & CornerVertex,float Radius,uint8 BevelSubdivisions,bool bConvex)
```

AST · строки 342–403

```
347 Если (BevelSubdivisions == 0 || Radius <= 0)
349   Возвращает { 0.f, CornerVertex - LineIn.GetSafeNormal() * Radius, CornerVertex + LineOut.GetSafeNormal() * Radius, CornerVertex, bConvex, FVector2D::ZeroVector, BevelSubdivisions, true }
361 Объявляет — float Angle = FMath::RadiansToDegrees(FMath::Acos( FVector2D::DotProduct(LineIn, LineOut) / (LineIn.Size() * LineOut.Size()) ));
365 Объявляет — FVector2D Start = CornerVertex - (LineIn.GetSafeNormal() * Radius);
366 Объявляет — FVector2D End = CornerVertex + (LineOut.GetSafeNormal() * Radius);
367 Объявляет — FVector2D MidPoint = (Start + End) / 2.f;
369 Объявляет — FVector2D CenterOfRotationDirection = (MidPoint - CornerVertex).GetSafeNormal();
370 Объявляет — float HalfMidpointDistance = (End - Start).Size() / 2.f;
371 Объявляет — float DistanceToCenterOfRotationMultiplier = FMath::Tan(FMath::DegreesToRadians(Angle / 2.f));
372 Объявляет — FVector2D CenterOfRotation = MidPoint + (CenterOfRotationDirection * HalfMidpointDistance / DistanceToCenterOfRotationMultiplier);
376 Объявляет — FVector2D VertexAnchor;
380 Если (bConvex)
382   Объявляет — float MidpointCenterRotation = (MidPoint - CenterOfRotation).Size() ;
383   Объявляет — float RotationLength = (Start - CenterOfRotation).Size();
384   Записывает в VertexAnchor значение (MidPoint - CenterOfRotation).GetSafeNormal() * (MidpointCenterRotation + RotationLength) / 2.f
385   Обновляет VertexAnchor операцией += с CenterOfRotation
388 Иначе
390   Записывает в VertexAnchor значение CornerVertex
393 Возвращает { Angle, Start, End, VertexAnchor, bConvex, CenterOfRotation, BevelSubdivisions, true }
```

<a id="sym-846931"></a>

## UAvaShapeRoundedPolygonDynamicMesh::CreateRoundedCorner

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeRoundedPolygonDynMesh.cpp, строка 405 · function

```
void UAvaShapeRoundedPolygonDynamicMesh::CreateRoundedCorner(UAvaShape2DDynMeshBase * InDynamicMesh,FAvaShapeMesh & InMesh,const FVector2D & CornerVertex,const FAvaShapeRoundedCornerMetrics & CornerInfo,bool bAddConcaveCornerInsert)
```

AST · строки 405–501

```
410 Объявляет — const FVector StartUnit = UKismetMathLibrary::GetDirectionUnitVector(FVector(CornerInfo.VertexAnchor.Location, 0), FVector(CornerInfo.Start.Location, 0));
411 Объявляет — const FVector EndUnit = UKismetMathLibrary::GetDirectionUnitVector(FVector(CornerInfo.VertexAnchor.Location, 0), FVector(CornerInfo.End.Location, 0));
413 Объявляет — const FVector Normal = StartUnit.Cross(EndUnit);
415 Если (Normal.Z == 0)
417   Завершает вызов без значения
420 Объявляет — const bool bReverse = (Normal.Z < 0);
422 Если (CornerInfo.Angle <= 0)
424   Если (!CornerInfo.bConvex)
426     Вызывает InDynamicMesh->AddVertex(InMesh, CornerInfo.VertexAnchor)
428     Если (bReverse)
430       Вызывает InDynamicMesh->AddVertex(InMesh, CornerInfo.End)
433     Вызывает InDynamicMesh->AddVertex(InMesh, CornerInfo.Start)
435     Если (!bReverse)
437       Вызывает InDynamicMesh->AddVertex(InMesh, CornerInfo.End)
441   Завершает вызов без значения
444 Объявляет — FVector2D InitialVector = CornerInfo.Start - CornerInfo.CenterOfRotation;
445 Объявляет — float AnglePerFace = CornerInfo.Angle / static_cast<float>(CornerInfo.BevelSubdivisions);
448 Если (CornerInfo.bConvex)
450   Если (bAddConcaveCornerInsert)
452     Вызывает InDynamicMesh->AddVertex(InMesh, CornerInfo.VertexAnchor)
454     Если (!bReverse)
456       Вызывает InDynamicMesh->AddVertex(InMesh, CornerInfo.Start)
457       Вызывает InDynamicMesh->AddVertex(InMesh, CornerInfo.End)
460     Иначе
462       Вызывает InDynamicMesh->AddVertex(InMesh, CornerInfo.End)
463       Вызывает InDynamicMesh->AddVertex(InMesh, CornerInfo.Start)
468 Объявляет — TArray<FAvaShapeCachedVertex2D> CornerVertices;
469 Вызывает CornerVertices.Add(CornerInfo.Start)
471 Объявляет — FVector2D HalfwayRotation = InitialVector.GetRotated(CornerInfo.Angle / 2.f) + CornerInfo.CenterOfRotation;
472 Объявляет — float HalfwayDistance = (CornerVertex - HalfwayRotation).SizeSquared();
473 Объявляет — float StartDistance = (CornerVertex - CornerInfo.Start).SizeSquared();
474 Объявляет — float Multiplier = (HalfwayDistance < StartDistance) ? 1.f : -1.f;
476 Цикл — for (int32 FaceIdx = 1; FaceIdx < CornerInfo.BevelSubdivisions; ++FaceIdx)
478   Объявляет — FVector2D RotatedLine = InitialVector.GetRotated(AnglePerFace * Multiplier * FaceIdx);
479   Обновляет RotatedLine операцией += с CornerInfo.CenterOfRotation
480   Вызывает CornerVertices.Add(RotatedLine)
483 Вызывает CornerVertices.Add(CornerInfo.End)
485 Цикл — for (int32 FaceIdx = 0; FaceIdx < CornerInfo.BevelSubdivisions; ++FaceIdx)
487   Вызывает InDynamicMesh->AddVertex(InMesh, CornerInfo.VertexAnchor)
489   Если (bReverse != CornerInfo.bConvex)
491     Вызывает InDynamicMesh->AddVertex(InMesh, CornerVertices[FaceIdx + 1])
492     Вызывает InDynamicMesh->AddVertex(InMesh, CornerVertices[FaceIdx])
495   Иначе
497     Вызывает InDynamicMesh->AddVertex(InMesh, CornerVertices[FaceIdx])
498     Вызывает InDynamicMesh->AddVertex(InMesh, CornerVertices[FaceIdx + 1])
```

<a id="sym-846932"></a>

## UAvaShapeSphereDynamicMesh::SetNumSides

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeSphereDynMesh.cpp, строка 10 · function

```
void UAvaShapeSphereDynamicMesh::SetNumSides(uint8 InNumSides)
```

AST · строки 10–24

```
12 Если (NumSides == InNumSides)
14   Завершает вызов без значения
17 Если (InNumSides < UAvaShapeSphereDynamicMesh::MinNumSides || InNumSides > UAvaShapeSphereDynamicMesh::MaxNumSides)
19   Завершает вызов без значения
22 Записывает в NumSides значение InNumSides
23 Вызывает OnNumSidesChanged()
```

<a id="sym-846933"></a>

## UAvaShapeSphereDynamicMesh::SetStartLatitude

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeSphereDynMesh.cpp, строка 26 · function

```
void UAvaShapeSphereDynamicMesh::SetStartLatitude(float InDegree)
```

AST · строки 26–40

```
28 Если (StartLatitude == InDegree)
30   Завершает вызов без значения
33 Если (InDegree < 0.0f || InDegree > 360.f)
35   Завершает вызов без значения
38 Записывает в StartLatitude значение InDegree
39 Вызывает OnStartLatitudeChanged()
```

<a id="sym-846934"></a>

## UAvaShapeSphereDynamicMesh::SetLatitudeDegree

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeSphereDynMesh.cpp, строка 42 · function

```
void UAvaShapeSphereDynamicMesh::SetLatitudeDegree(float InDegree)
```

AST · строки 42–56

```
44 Если (LatitudeDegree == InDegree)
46   Завершает вызов без значения
49 Если (InDegree < 0.0f || InDegree > 360.f)
51   Завершает вызов без значения
54 Записывает в LatitudeDegree значение InDegree
55 Вызывает OnLatitudeDegreeChanged()
```

<a id="sym-846935"></a>

## UAvaShapeSphereDynamicMesh::SetStartLongitude

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeSphereDynMesh.cpp, строка 58 · function

```
void UAvaShapeSphereDynamicMesh::SetStartLongitude(float InDegree)
```

AST · строки 58–78

```
60 Если (StartLongitude == InDegree)
62   Завершает вызов без значения
65 Если (InDegree < 0.0f || InDegree > 180.f)
67   Завершает вызов без значения
70 Если (InDegree > EndLongitude)
72   Завершает вызов без значения
75 Записывает в PreEditStartLongitude значение StartLongitude
76 Записывает в StartLongitude значение InDegree
77 Вызывает OnStartLongitudeChanged()
```

<a id="sym-846936"></a>

## UAvaShapeSphereDynamicMesh::SetEndLongitude

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeSphereDynMesh.cpp, строка 80 · function

```
void UAvaShapeSphereDynamicMesh::SetEndLongitude(float InDegree)
```

AST · строки 80–100

```
82 Если (EndLongitude == InDegree)
84   Завершает вызов без значения
87 Если (InDegree < 0.01f || InDegree > 180.f)
89   Завершает вызов без значения
92 Если (InDegree < StartLongitude)
94   Завершает вызов без значения
97 Записывает в PreEditEndLongitude значение EndLongitude
98 Записывает в EndLongitude значение InDegree
99 Вызывает OnEndLongitudeChanged()
```

<a id="sym-846937"></a>

## UAvaShapeSphereDynamicMesh::PreEditChange

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeSphereDynMesh.cpp, строка 103 · function

```
void UAvaShapeSphereDynamicMesh::PreEditChange(FProperty * PropertyAboutToChange)
```

AST · строки 103–109

```
105 Вызывает Super::PreEditChange(PropertyAboutToChange)
107 Записывает в PreEditEndLongitude значение EndLongitude
108 Записывает в PreEditStartLongitude значение StartLongitude
```

<a id="sym-846938"></a>

## UAvaShapeSphereDynamicMesh::PostEditChangeProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeSphereDynMesh.cpp, строка 111 · function

```
void UAvaShapeSphereDynamicMesh::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 111–146

```
113 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
115 Объявляет — static FName NumSidesName = GET_MEMBER_NAME_CHECKED(UAvaShapeSphereDynamicMesh, NumSides);
116 Объявляет — static FName RadiusName = GET_MEMBER_NAME_CHECKED(UAvaShapeSphereDynamicMesh, Radius);
117 Объявляет — static FName StartLatitudeName = GET_MEMBER_NAME_CHECKED(UAvaShapeSphereDynamicMesh, StartLatitude);
118 Объявляет — static FName LatitudeDegreeName = GET_MEMBER_NAME_CHECKED(UAvaShapeSphereDynamicMesh, LatitudeDegree);
119 Объявляет — static FName StartLongitudeName = GET_MEMBER_NAME_CHECKED(UAvaShapeSphereDynamicMesh, StartLongitude);
120 Объявляет — static FName EndLongitudeName = GET_MEMBER_NAME_CHECKED(UAvaShapeSphereDynamicMesh, EndLongitude);
122 Если (PropertyChangedEvent.MemberProperty->GetFName() == NumSidesName)
124   Вызывает OnNumSidesChanged()
126 Иначе
126   Если (PropertyChangedEvent.MemberProperty->GetFName() == RadiusName)
128     Вызывает OnRadiusChanged()
130   Иначе
130     Если (PropertyChangedEvent.MemberProperty->GetFName() == StartLatitudeName)
132       Вызывает OnStartLatitudeChanged()
134     Иначе
134       Если (PropertyChangedEvent.MemberProperty->GetFName() == LatitudeDegreeName)
136         Вызывает OnLatitudeDegreeChanged()
138       Иначе
138         Если (PropertyChangedEvent.MemberProperty->GetFName() == StartLongitudeName)
140           Вызывает OnStartLongitudeChanged()
142         Иначе
142           Если (PropertyChangedEvent.MemberProperty->GetFName() == EndLongitudeName)
144             Вызывает OnEndLongitudeChanged()
```

<a id="sym-846939"></a>

## UAvaShapeSphereDynamicMesh::RegisterMeshes

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeSphereDynMesh.cpp, строка 149 · function

```
void UAvaShapeSphereDynamicMesh::RegisterMeshes()
```

AST · строки 149–166

```
152 Объявляет — FAvaShapeMeshData TopMesh(MESH_INDEX_TOP, TEXT("Top"), false);
154 Объявляет — FAvaShapeMeshData BottomMesh(MESH_INDEX_BOTTOM, TEXT("Bottom"), false);
156 Объявляет — FAvaShapeMeshData StartMesh(MESH_INDEX_START, TEXT("Start"), false);
158 Объявляет — FAvaShapeMeshData EndMesh(MESH_INDEX_END, TEXT("End"), false);
160 Вызывает RegisterMesh(TopMesh)
161 Вызывает RegisterMesh(BottomMesh)
162 Вызывает RegisterMesh(StartMesh)
163 Вызывает RegisterMesh(EndMesh)
165 Возвращает Super::RegisterMeshes()
```

<a id="sym-846940"></a>

## UAvaShapeSphereDynamicMesh::IsMeshVisible

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeSphereDynMesh.cpp, строка 168 · function

```
bool UAvaShapeSphereDynamicMesh::IsMeshVisible(int32 MeshIndex)
```

AST · строки 168–188

```
170 Если (LatitudeDegree < UE_KINDA_SMALL_NUMBER)
172   Возвращает false
175 Выбор ветви — switch (MeshIndex)
177   Ветка (MESH_INDEX_TOP)
178     Возвращает StartLongitude > 0.f
179   Ветка (MESH_INDEX_BOTTOM)
180     Возвращает EndLongitude < 180.f
181   Ветка (MESH_INDEX_START)
182   Ветка (MESH_INDEX_END)
183     Возвращает LatitudeDegree < 360.f
184   Ветка default
184     Операция — ;
187 Возвращает true
```

<a id="sym-846941"></a>

## UAvaShapeSphereDynamicMesh::OnNumSidesChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeSphereDynMesh.cpp, строка 190 · function

```
void UAvaShapeSphereDynamicMesh::OnNumSidesChanged()
```

AST · строки 190–194

```
192 Записывает в NumSides значение FMath::Clamp(NumSides, UAvaShapeSphereDynamicMesh::MinNumSides, UAvaShapeSphereDynamicMesh::MaxNumSides)
193 Вызывает MarkAllMeshesDirty()
```

<a id="sym-846942"></a>

## UAvaShapeSphereDynamicMesh::OnRadiusChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeSphereDynMesh.cpp, строка 196 · function

```
void UAvaShapeSphereDynamicMesh::OnRadiusChanged()
```

Передаёт управление MarkAllMeshesDirty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 196–199

```
198 Вызывает MarkAllMeshesDirty()
```

<a id="sym-846943"></a>

## UAvaShapeSphereDynamicMesh::OnStartLatitudeChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeSphereDynMesh.cpp, строка 201 · function

```
void UAvaShapeSphereDynamicMesh::OnStartLatitudeChanged()
```

Передаёт управление MarkAllMeshesDirty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 201–204

```
203 Вызывает MarkAllMeshesDirty()
```

<a id="sym-846944"></a>

## UAvaShapeSphereDynamicMesh::OnLatitudeDegreeChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeSphereDynMesh.cpp, строка 206 · function

```
void UAvaShapeSphereDynamicMesh::OnLatitudeDegreeChanged()
```

Передаёт управление MarkAllMeshesDirty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 206–209

```
208 Вызывает MarkAllMeshesDirty()
```

<a id="sym-846945"></a>

## UAvaShapeSphereDynamicMesh::OnStartLongitudeChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeSphereDynMesh.cpp, строка 211 · function

```
void UAvaShapeSphereDynamicMesh::OnStartLongitudeChanged()
```

AST · строки 211–219

```
213 Если (StartLongitude > EndLongitude)
215   Записывает в StartLongitude значение PreEditStartLongitude
216   Завершает вызов без значения
218 Вызывает MarkAllMeshesDirty()
```

<a id="sym-846946"></a>

## UAvaShapeSphereDynamicMesh::OnEndLongitudeChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeSphereDynMesh.cpp, строка 221 · function

```
void UAvaShapeSphereDynamicMesh::OnEndLongitudeChanged()
```

AST · строки 221–229

```
223 Если (EndLongitude < StartLongitude)
225   Записывает в EndLongitude значение PreEditEndLongitude
226   Завершает вызов без значения
228 Вызывает MarkAllMeshesDirty()
```

<a id="sym-846947"></a>

## UAvaShapeSphereDynamicMesh::CreateBaseUVs

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeSphereDynMesh.cpp, строка 231 · function

```
bool UAvaShapeSphereDynamicMesh::CreateBaseUVs(FAvaShapeMesh & BaseMesh,FAvaShapeMaterialUVParameters & InUseParams)
```

AST · строки 231–248

```
233 Объявляет — const float Fraction = (1.f / NumSides);
235 Цикл — for (int32 LonIdx = 0; LonIdx < NumSides; LonIdx++)
237   Цикл — for (int32 LatIdx = 0; LatIdx < NumSides; LatIdx++)
239     Вызывает BaseMesh.UVs.Add(FVector2D((Fraction * LonIdx), (Fraction * LatIdx)))
240     Вызывает BaseMesh.UVs.Add(FVector2D((Fraction * LonIdx), (Fraction * (LatIdx + 1))))
241     Вызывает BaseMesh.UVs.Add(FVector2D((Fraction * (LonIdx + 1)), (Fraction * LatIdx)))
242     Вызывает BaseMesh.UVs.Add(FVector2D((Fraction * (LonIdx + 1)), (Fraction * (LatIdx + 1))))
246 Возвращает Super::ApplyUVsManually(BaseMesh) && Super::ApplyUVsTransform(BaseMesh, InUseParams, FVector2D(1, 1), FVector2D(0), 90.f)
```

<a id="sym-846948"></a>

## UAvaShapeSphereDynamicMesh::GenerateBaseMeshSections

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeSphereDynMesh.cpp, строка 250 · function

```
bool UAvaShapeSphereDynamicMesh::GenerateBaseMeshSections(FAvaShapeMesh & BaseMesh)
```

AST · строки 250–307

```
253 Объявляет — const float LonDegree = FMath::Max(EndLongitude - StartLongitude, 1.0);
254 Объявляет — const float LatDegree = LatitudeDegree;
256 Объявляет — const float LatAngle = LatDegree / NumSides;
257 Объявляет — const FVector LatAxis = FVector::ZAxisVector;
259 Объявляет — const float LonAngle = LonDegree / NumSides;
260 Объявляет — const FVector LonAxis = FVector::YAxisVector;
262 Объявляет — const float SphereRadius = Radius * (Size3D.Z / 2.f);
264 Объявляет — const float ScaleX = Size3D.X / Size3D.Z;
265 Объявляет — const float ScaleY = Size3D.Y / Size3D.Z;
266 Объявляет — const FVector Scale(ScaleX, ScaleY, 1.0f);
268 Объявляет — const FVector InitialNormal = FVector(0, 0, 1).RotateAngleAxis(StartLongitude, LonAxis);
269 Объявляет — const FVector InitialLocation = FVector(0, 0, SphereRadius).RotateAngleAxis(StartLongitude, LonAxis);
270 Цикл — for (int32 LonIdx = 0; LonIdx < NumSides; LonIdx++)
272   Объявляет — const float CurLonAngle = LonAngle * LonIdx;
273   Объявляет — const float NextLonAngle = LonAngle * (LonIdx + 1);
275   Объявляет — const FVector CurLonLocation = InitialLocation.RotateAngleAxis(CurLonAngle, LonAxis);
276   Объявляет — const FVector CurLonNormal = InitialNormal.RotateAngleAxis(CurLonAngle, LonAxis);
278   Объявляет — const FVector NextLonLocation = InitialLocation.RotateAngleAxis(NextLonAngle, LonAxis);
279   Объявляет — const FVector NextLonNormal = InitialNormal.RotateAngleAxis(NextLonAngle, LonAxis);
281   Цикл — for (int32 LatIdx = 0; LatIdx < NumSides; LatIdx++)
283     Объявляет — const float CurLatAngle = StartLatitude + (LatAngle * LatIdx);
284     Объявляет — const float NextLatAngle = StartLatitude + (LatAngle * (LatIdx + 1));
286     Объявляет — const FVector CurLocation = CurLonLocation.RotateAngleAxis(CurLatAngle, LatAxis) * Scale;
287     Объявляет — const FVector CurNormal = CurLonNormal.RotateAngleAxis(CurLatAngle, LatAxis);
288     Вызывает AddVertexRaw(BaseMesh, CurLocation, CurNormal)
290     Объявляет — const FVector NextLocation = CurLonLocation.RotateAngleAxis(NextLatAngle, LatAxis) * Scale;
291     Объявляет — const FVector NextNormal = CurLonNormal.RotateAngleAxis(NextLatAngle, LatAxis);
292     Объявляет — int32 NextIdx = AddVertexRaw(BaseMesh, NextLocation, NextNormal);
294     Объявляет — const FVector OffLocation = NextLonLocation.RotateAngleAxis(CurLatAngle, LatAxis) * Scale;
295     Объявляет — const FVector OffNormal = NextLonNormal.RotateAngleAxis(CurLatAngle, LatAxis);
296     Объявляет — int32 OffIdx = AddVertexRaw(BaseMesh, OffLocation, OffNormal);
298     Объявляет — const FVector NextOffLocation = NextLonLocation.RotateAngleAxis(NextLatAngle, LatAxis) * Scale;
299     Объявляет — const FVector NextOffNormal = NextLonNormal.RotateAngleAxis(NextLatAngle, LatAxis);
300     Объявляет — int32 NextOffIdx = AddVertexRaw(BaseMesh, NextOffLocation, NextOffNormal);
301     Вызывает AddVertex(BaseMesh, OffIdx)
302     Вызывает AddVertex(BaseMesh, NextIdx)
306 Возвращает true
```

<a id="sym-846949"></a>

## UAvaShapeSphereDynamicMesh::CreateUVs

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeSphereDynMesh.cpp, строка 309 · function

```
bool UAvaShapeSphereDynamicMesh::CreateUVs(FAvaShapeMesh & InMesh,FAvaShapeMaterialUVParameters & InParams)
```

AST · строки 309–332

```
311 Если (InMesh.Vertices.Num() == 0)
313   Возвращает false
316 Выбор ветви — switch (InMesh.GetMeshIndex())
318   Ветка MESH_INDEX_PRIMARY
319     Возвращает CreateBaseUVs(InMesh, InParams)
320   Ветка MESH_INDEX_TOP
321     Возвращает CreateTopUVs(InMesh, InParams)
322   Ветка MESH_INDEX_BOTTOM
323     Возвращает CreateBottomUVs(InMesh, InParams)
324   Ветка MESH_INDEX_START
325     Возвращает CreateStartUVs(InMesh, InParams)
326   Ветка MESH_INDEX_END
327     Возвращает CreateEndUVs(InMesh, InParams)
328   Ветка default
328     Операция — ;
331 Возвращает Super::CreateUVs(InMesh, InParams)
```

<a id="sym-846950"></a>

## UAvaShapeSphereDynamicMesh::CanUpdateMeshInAnyThread

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeSphereDynMesh.cpp, строка 334 · function

```
bool UAvaShapeSphereDynamicMesh::CanUpdateMeshInAnyThread() const
```

AST · строки 334–337

```
336 Возвращает GetClass() == UAvaShapeSphereDynamicMesh::StaticClass()
```

<a id="sym-846951"></a>

## UAvaShapeSphereDynamicMesh::CreateMesh

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeSphereDynMesh.cpp, строка 339 · function

```
bool UAvaShapeSphereDynamicMesh::CreateMesh(FAvaShapeMesh & InMesh)
```

AST · строки 339–362

```
341 Если (!Super::CreateMesh(InMesh))
343   Возвращает false
346 Выбор ветви — switch (InMesh.GetMeshIndex())
348   Ветка MESH_INDEX_PRIMARY
349     Возвращает GenerateBaseMeshSections(InMesh)
350   Ветка MESH_INDEX_TOP
351     Возвращает GenerateTopMeshSections(InMesh)
352   Ветка MESH_INDEX_BOTTOM
353     Возвращает GenerateBottomMeshSections(InMesh)
354   Ветка MESH_INDEX_START
355     Возвращает GenerateStartMeshSections(InMesh)
356   Ветка MESH_INDEX_END
357     Возвращает GenerateEndMeshSections(InMesh)
358   Ветка default
358     Операция — ;
361 Возвращает true
```

<a id="sym-846952"></a>

## UAvaShapeSphereDynamicMesh::CreateTopUVs

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeSphereDynMesh.cpp, строка 364 · function

```
bool UAvaShapeSphereDynamicMesh::CreateTopUVs(FAvaShapeMesh & TopMesh,FAvaShapeMaterialUVParameters & InUseParams)
```

AST · строки 364–372

```
366 Объявляет — const float RatioX = FVector(0, 0, 1).RotateAngleAxis(StartLongitude, FVector::YAxisVector).X;
367 Объявляет — const float RatioY = FVector(0, 0, 1).RotateAngleAxis(StartLongitude, FVector::XAxisVector).Y;
368 Объявляет — const FVector2D Size = FVector2D(Size3D.X, Size3D.Y) * Radius * FVector2D(RatioX, RatioY);
370 Возвращает ApplyUVsPlanarProjection(TopMesh, FRotator(180, 180, 0), Size) && ApplyUVsTransform(TopMesh, InUseParams, FVector2D(Size3D.X, Size3D.Y), FVector2D(0.5, 0.5))
```

<a id="sym-846953"></a>

## UAvaShapeSphereDynamicMesh::GenerateTopMeshSections

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeSphereDynMesh.cpp, строка 374 · function

```
bool UAvaShapeSphereDynamicMesh::GenerateTopMeshSections(FAvaShapeMesh & TopMesh)
```

AST · строки 374–419

```
377 Объявляет — const float LatDegree = LatitudeDegree;
379 Объявляет — const float LatAngle = LatDegree / NumSides;
380 Объявляет — const FVector LatAxis = FVector::ZAxisVector;
382 Объявляет — const FVector LonAxis = FVector::YAxisVector;
384 Объявляет — const float SphereRadius = Radius * (Size3D.Z / 2.f);
386 Объявляет — const float ScaleX = Size3D.X / Size3D.Z;
387 Объявляет — const float ScaleY = Size3D.Y / Size3D.Z;
388 Объявляет — const FVector Scale(ScaleX, ScaleY, 1.0f);
390 Объявляет — const FVector InitialNormal = FVector(0, 0, 1);
391 Объявляет — const FVector InitialLocation = FVector(0, 0, SphereRadius).RotateAngleAxis(StartLongitude, LonAxis);
393 Объявляет — int32 NextCurIdx = INDEX_NONE;
394 Объявляет — const float CenterLocZ = ((InitialLocation + InitialLocation.RotateAngleAxis(180.f, LatAxis)) / 2).Z;
396 Объявляет — const FAvaShapeCachedVertex3D BaseVertexCached = CacheVertexCreate(TopMesh, FVector(0, 0, CenterLocZ), InitialNormal);
397 Цикл — for (int32 LatIdx = 0; LatIdx < NumSides; LatIdx++)
399   Объявляет — const float CurLatAngle = StartLatitude + (LatAngle * LatIdx);
400   Объявляет — const float NextLatAngle = StartLatitude + (LatAngle * (LatIdx + 1));
402   Если (NextCurIdx != INDEX_NONE)
404     Вызывает AddVertex(TopMesh, NextCurIdx)
406   Иначе
408     Объявляет — const FVector CurLocation = InitialLocation.RotateAngleAxis(CurLatAngle, LatAxis) * Scale;
409     Вызывает AddVertexRaw(TopMesh, CurLocation, InitialNormal)
412   Вызывает AddVertex(TopMesh, BaseVertexCached)
414   Объявляет — const FVector NextLocation = InitialLocation.RotateAngleAxis(NextLatAngle, LatAxis) * Scale;
415   Записывает в NextCurIdx значение AddVertexRaw(TopMesh, NextLocation, InitialNormal)
418 Возвращает true
```

<a id="sym-846954"></a>

## UAvaShapeSphereDynamicMesh::CreateBottomUVs

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeSphereDynMesh.cpp, строка 421 · function

```
bool UAvaShapeSphereDynamicMesh::CreateBottomUVs(FAvaShapeMesh & BottomMesh,FAvaShapeMaterialUVParameters & InUseParams)
```

AST · строки 421–429

```
423 Объявляет — const float RatioX = FVector(0, 0, 1).RotateAngleAxis(EndLongitude, FVector::YAxisVector).X;
424 Объявляет — const float RatioY = FVector(0, 0, 1).RotateAngleAxis(EndLongitude, FVector::XAxisVector).Y;
425 Объявляет — const FVector2D Size = FVector2D(Size3D.X, Size3D.Y) * Radius * FVector2D(RatioX, RatioY);
427 Возвращает ApplyUVsPlanarProjection(BottomMesh, FRotator(180, 0, 180), Size) && ApplyUVsTransform(BottomMesh, InUseParams, FVector2D(Size3D.X, Size3D.Y), FVector2D(0.5, 0.5))
```

<a id="sym-846955"></a>

## UAvaShapeSphereDynamicMesh::GenerateBottomMeshSections

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeSphereDynMesh.cpp, строка 431 · function

```
bool UAvaShapeSphereDynamicMesh::GenerateBottomMeshSections(FAvaShapeMesh & BottomMesh)
```

AST · строки 431–476

```
434 Объявляет — const float LatDegree = LatitudeDegree;
436 Объявляет — const float LatAngle = LatDegree / NumSides;
437 Объявляет — const FVector LatAxis = FVector::ZAxisVector;
439 Объявляет — const FVector LonAxis = FVector::YAxisVector;
441 Объявляет — const float SphereRadius = Radius * (Size3D.Z / 2.f);
443 Объявляет — const float ScaleX = Size3D.X / Size3D.Z;
444 Объявляет — const float ScaleY = Size3D.Y / Size3D.Z;
445 Объявляет — const FVector Scale(ScaleX, ScaleY, 1.0f);
447 Объявляет — const FVector InitialNormal = FVector(0, 0, -1);
448 Объявляет — const FVector InitialLocation = FVector(0, 0, SphereRadius).RotateAngleAxis(EndLongitude, LonAxis);
450 Объявляет — int32 NextCurIdx = INDEX_NONE;
451 Объявляет — const float CenterLocZ = ((InitialLocation + InitialLocation.RotateAngleAxis(180.f, LatAxis)) / 2).Z;
453 Объявляет — const FAvaShapeCachedVertex3D BaseVertexCached = CacheVertexCreate(BottomMesh, FVector(0, 0, CenterLocZ), InitialNormal);
454 Цикл — for (int32 LatIdx = 0; LatIdx < NumSides; LatIdx++)
456   Объявляет — const float CurLatAngle = StartLatitude + (LatAngle * LatIdx);
457   Объявляет — const float NextLatAngle = StartLatitude + (LatAngle * (LatIdx + 1));
459   Если (NextCurIdx != INDEX_NONE)
461     Вызывает AddVertex(BottomMesh, NextCurIdx)
463   Иначе
465     Объявляет — const FVector CurLocation = InitialLocation.RotateAngleAxis(CurLatAngle, LatAxis) * Scale;
466     Вызывает AddVertexRaw(BottomMesh, CurLocation, InitialNormal)
469   Объявляет — const FVector NextLocation = InitialLocation.RotateAngleAxis(NextLatAngle, LatAxis) * Scale;
470   Записывает в NextCurIdx значение AddVertexRaw(BottomMesh, NextLocation, InitialNormal)
472   Вызывает AddVertex(BottomMesh, BaseVertexCached)
475 Возвращает true
```

<a id="sym-846956"></a>

## UAvaShapeSphereDynamicMesh::CreateStartUVs

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeSphereDynMesh.cpp, строка 478 · function

```
bool UAvaShapeSphereDynamicMesh::CreateStartUVs(FAvaShapeMesh & StartMesh,FAvaShapeMaterialUVParameters & InUseParams)
```

AST · строки 478–491

```
480 Объявляет — const FVector Axis = FVector(1, 0, 0).RotateAngleAxis(StartLatitude, FVector::ZAxisVector);
483 Объявляет — FRotator Rot = UKismetMathLibrary::MakeRotFromX(Axis);
484 Записывает в Rot.Roll значение 90
486 Объявляет — const float HSize = FMath::Sqrt(FMath::Pow(Axis.X * Size3D.X, 2) + FMath::Pow(Axis.Y * Size3D.Y, 2));
487 Объявляет — const FVector2D Size(HSize * Radius, Size3D.Z * Radius);
489 Возвращает ApplyUVsPlanarProjection(StartMesh, Rot, Size) && ApplyUVsTransform(StartMesh, InUseParams, Size, FVector2D(0, 0.5))
```

<a id="sym-846957"></a>

## UAvaShapeSphereDynamicMesh::GenerateStartMeshSections

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeSphereDynMesh.cpp, строка 493 · function

```
bool UAvaShapeSphereDynamicMesh::GenerateStartMeshSections(FAvaShapeMesh & StartMesh)
```

AST · строки 493–561

```
496 Объявляет — const float LonDegree = FMath::Max(EndLongitude - StartLongitude, 1.0);
498 Объявляет — const float LonAngle = LonDegree / NumSides;
499 Объявляет — const FVector LonAxis = FVector::YAxisVector;
500 Объявляет — const FVector LatAxis = FVector::ZAxisVector;
502 Объявляет — const float SphereRadius = Radius * (Size3D.Z / 2.f);
504 Объявляет — const float ScaleX = Size3D.X / Size3D.Z;
505 Объявляет — const float ScaleY = Size3D.Y / Size3D.Z;
506 Объявляет — const FVector Scale(ScaleX, ScaleY, 1.0f);
508 Объявляет — const FVector InitialNormal = FVector(0, -1, 0).RotateAngleAxis(StartLongitude, LonAxis);
509 Объявляет — const FVector InitialLocation = FVector(0, 0, SphereRadius).RotateAngleAxis(StartLongitude, LonAxis);
511 Объявляет — int32 NextCurIdx = INDEX_NONE;
513 Объявляет — const FVector TopLoc = InitialLocation;
514 Объявляет — const float CenterTopLoc = ((TopLoc + TopLoc.RotateAngleAxis(180.f, LatAxis)) / 2).Z;
515 Объявляет — const FVector BottomLoc = InitialLocation.RotateAngleAxis(EndLongitude - StartLongitude, LonAxis);
516 Объявляет — const float CenterBottomLoc = ((BottomLoc + BottomLoc.RotateAngleAxis(180.f, LatAxis)) / 2).Z;
517 Объявляет — const float CenterLocZ = (CenterTopLoc + CenterBottomLoc) / 2;
519 Объявляет — const FAvaShapeCachedVertex3D BaseVertexCached = CacheVertexCreate(StartMesh, FVector(0, 0, CenterLocZ), InitialNormal.RotateAngleAxis(StartLatitude, LatAxis));
520 Объявляет — int32 FirstVertexIdx = INDEX_NONE;
521 Цикл — for (int32 LonIdx = 0; LonIdx < NumSides; LonIdx++)
523   Объявляет — const float CurLonAngle = LonAngle * LonIdx;
524   Объявляет — const float NextLonAngle = LonAngle * (LonIdx + 1);
526   Если (NextCurIdx != INDEX_NONE)
528     Вызывает AddVertex(StartMesh, NextCurIdx)
530   Иначе
532     Объявляет — const FVector CurLocation = InitialLocation.RotateAngleAxis(CurLonAngle, LonAxis).RotateAngleAxis(StartLatitude, LatAxis) * Scale;
533     Объявляет — const FVector CurNormal = InitialNormal.RotateAngleAxis(CurLonAngle, LonAxis).RotateAngleAxis(StartLatitude, LatAxis);
534     Записывает в FirstVertexIdx значение AddVertexRaw(StartMesh, CurLocation, CurNormal)
537   Объявляет — const FVector NextLocation = InitialLocation.RotateAngleAxis(NextLonAngle, LonAxis).RotateAngleAxis(StartLatitude, LatAxis) * Scale;
538   Объявляет — const FVector NextNormal = InitialNormal.RotateAngleAxis(NextLonAngle, LonAxis).RotateAngleAxis(StartLatitude, LatAxis);
539   Записывает в NextCurIdx значение AddVertexRaw(StartMesh, NextLocation, NextNormal)
541   Вызывает AddVertex(StartMesh, BaseVertexCached)
545 Если (StartLongitude > 0.f)
547   Вызывает AddVertex(StartMesh, BaseVertexCached)
548   Вызывает AddVertexRaw(StartMesh, FVector(0, 0, CenterTopLoc), InitialNormal.RotateAngleAxis(StartLatitude, LatAxis))
549   Вызывает AddVertex(StartMesh, FirstVertexIdx)
553 Если (EndLongitude < 180.f)
555   Вызывает AddVertex(StartMesh, BaseVertexCached)
556   Вызывает AddVertex(StartMesh, NextCurIdx)
557   Вызывает AddVertexRaw(StartMesh, FVector(0, 0, CenterBottomLoc), InitialNormal.RotateAngleAxis(StartLatitude, LatAxis))
560 Возвращает true
```

<a id="sym-846958"></a>

## UAvaShapeSphereDynamicMesh::CreateEndUVs

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeSphereDynMesh.cpp, строка 564 · function

```
bool UAvaShapeSphereDynamicMesh::CreateEndUVs(FAvaShapeMesh & EndMesh,FAvaShapeMaterialUVParameters & InUseParams)
```

AST · строки 564–577

```
566 Объявляет — const FVector Axis = FVector(1, 0, 0).RotateAngleAxis(StartLatitude + LatitudeDegree, FVector::ZAxisVector);
569 Объявляет — FRotator Rot = UKismetMathLibrary::MakeRotFromX(Axis);
570 Записывает в Rot.Roll значение 90
572 Объявляет — const float HSize = FMath::Sqrt(FMath::Pow(Axis.X * Size3D.X, 2) + FMath::Pow(Axis.Y * Size3D.Y, 2));
573 Объявляет — const FVector2D Size(HSize * Radius, Size3D.Z * Radius);
575 Возвращает ApplyUVsPlanarProjection(EndMesh, Rot, Size) && ApplyUVsTransform(EndMesh, InUseParams, Size, FVector2D(0, 0.5))
```

<a id="sym-846959"></a>

## UAvaShapeSphereDynamicMesh::GenerateEndMeshSections

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeSphereDynMesh.cpp, строка 579 · function

```
bool UAvaShapeSphereDynamicMesh::GenerateEndMeshSections(FAvaShapeMesh & EndMesh)
```

AST · строки 579–647

```
582 Объявляет — const float LonDegree = FMath::Max(EndLongitude - StartLongitude, 1.0);
584 Объявляет — const float LonAngle = LonDegree / NumSides;
585 Объявляет — const FVector LonAxis = FVector::YAxisVector;
586 Объявляет — const FVector LatAxis = FVector::ZAxisVector;
588 Объявляет — const float SphereRadius = Radius * (Size3D.Z / 2.f);
590 Объявляет — const float ScaleX = Size3D.X / Size3D.Z;
591 Объявляет — const float ScaleY = Size3D.Y / Size3D.Z;
592 Объявляет — const FVector Scale(ScaleX, ScaleY, 1.0f);
594 Объявляет — const FVector InitialNormal = FVector(0, 1, 0).RotateAngleAxis(StartLongitude, LonAxis);
595 Объявляет — const FVector InitialLocation = FVector(0, 0, SphereRadius).RotateAngleAxis(StartLongitude, LonAxis);
597 Объявляет — int32 NextCurIdx = INDEX_NONE;
599 Объявляет — const FVector TopLoc = InitialLocation;
600 Объявляет — const float CenterTopLoc = ((TopLoc + TopLoc.RotateAngleAxis(180.f, LatAxis)) / 2).Z;
601 Объявляет — const FVector BottomLoc = InitialLocation.RotateAngleAxis(EndLongitude - StartLongitude, LonAxis);
602 Объявляет — const float CenterBottomLoc = ((BottomLoc + BottomLoc.RotateAngleAxis(180.f, LatAxis)) / 2).Z;
603 Объявляет — const float CenterLocZ = (CenterTopLoc + CenterBottomLoc) / 2;
605 Объявляет — const FAvaShapeCachedVertex3D BaseVertexCached = CacheVertexCreate(EndMesh, FVector(0, 0, CenterLocZ), InitialNormal.RotateAngleAxis(StartLatitude + LatitudeDegree, LatAxis));
606 Объявляет — int32 FirstVertexIdx = INDEX_NONE;
607 Цикл — for (int32 LonIdx = 0; LonIdx < NumSides; LonIdx++)
609   Объявляет — const float CurLonAngle = LonAngle * LonIdx;
610   Объявляет — const float NextLonAngle = LonAngle * (LonIdx + 1);
612   Если (NextCurIdx != INDEX_NONE)
614     Вызывает AddVertex(EndMesh, NextCurIdx)
616   Иначе
618     Объявляет — const FVector CurLocation = InitialLocation.RotateAngleAxis(CurLonAngle, LonAxis).RotateAngleAxis(StartLatitude + LatitudeDegree, LatAxis) * Scale;
619     Объявляет — const FVector CurNormal = InitialNormal.RotateAngleAxis(CurLonAngle, LonAxis).RotateAngleAxis(StartLatitude + LatitudeDegree, LatAxis);
620     Записывает в FirstVertexIdx значение AddVertexRaw(EndMesh, CurLocation, CurNormal)
623   Вызывает AddVertex(EndMesh, BaseVertexCached)
625   Объявляет — const FVector NextLocation = InitialLocation.RotateAngleAxis(NextLonAngle, LonAxis).RotateAngleAxis(StartLatitude + LatitudeDegree, LatAxis) * Scale;
626   Объявляет — const FVector NextNormal = InitialNormal.RotateAngleAxis(NextLonAngle, LonAxis).RotateAngleAxis(StartLatitude + LatitudeDegree, LatAxis);
627   Записывает в NextCurIdx значение AddVertexRaw(EndMesh, NextLocation, NextNormal)
631 Если (StartLongitude > 0.f)
633   Вызывает AddVertex(EndMesh, BaseVertexCached)
634   Вызывает AddVertex(EndMesh, FirstVertexIdx)
635   Вызывает AddVertexRaw(EndMesh, FVector(0, 0, CenterTopLoc), InitialNormal.RotateAngleAxis(StartLatitude + LatitudeDegree, LatAxis))
639 Если (EndLongitude < 180.f)
641   Вызывает AddVertex(EndMesh, BaseVertexCached)
642   Вызывает AddVertexRaw(EndMesh, FVector(0, 0, CenterBottomLoc), InitialNormal.RotateAngleAxis(StartLatitude + LatitudeDegree, LatAxis))
643   Вызывает AddVertex(EndMesh, NextCurIdx)
646 Возвращает true
```

<a id="sym-846960"></a>

## UAvaShapeStarDynamicMesh::SetNumPoints

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeStarDynMesh.cpp, строка 7 · function

```
void UAvaShapeStarDynamicMesh::SetNumPoints(uint8 InNumPoints)
```

AST · строки 7–21

```
9 Если (NumPoints == InNumPoints)
11   Завершает вызов без значения
14 Если (InNumPoints < UAvaShapeStarDynamicMesh::MinNumPoints || InNumPoints > UAvaShapeStarDynamicMesh::MaxNumPoints)
16   Завершает вызов без значения
19 Записывает в NumPoints значение InNumPoints
20 Вызывает OnNumSidesChanged()
```

<a id="sym-846961"></a>

## UAvaShapeStarDynamicMesh::SetInnerSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeStarDynMesh.cpp, строка 23 · function

```
void UAvaShapeStarDynamicMesh::SetInnerSize(float InInnerSize)
```

AST · строки 23–37

```
25 Если (InnerSize == InInnerSize)
27   Завершает вызов без значения
30 Если (InInnerSize < 0.0f || InInnerSize > 0.99f)
32   Завершает вызов без значения
35 Записывает в InnerSize значение InInnerSize
36 Вызывает OnInnerSizeChanged()
```

<a id="sym-846962"></a>

## UAvaShapeStarDynamicMesh::PostEditChangeProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeStarDynMesh.cpp, строка 40 · function

```
void UAvaShapeStarDynamicMesh::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 40–55

```
42 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
44 Объявляет — static FName NumPointsName = GET_MEMBER_NAME_CHECKED(UAvaShapeStarDynamicMesh, NumPoints);
45 Объявляет — static FName InnerSizeName = GET_MEMBER_NAME_CHECKED(UAvaShapeStarDynamicMesh, InnerSize);
47 Если (PropertyChangedEvent.MemberProperty->GetFName() == NumPointsName)
49   Вызывает OnNumSidesChanged()
51 Иначе
51   Если (PropertyChangedEvent.MemberProperty->GetFName() == InnerSizeName)
53     Вызывает OnInnerSizeChanged()
```

<a id="sym-846963"></a>

## UAvaShapeStarDynamicMesh::OnNumSidesChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeStarDynMesh.cpp, строка 58 · function

```
void UAvaShapeStarDynamicMesh::OnNumSidesChanged()
```

AST · строки 58–62

```
60 Записывает в NumPoints значение FMath::Clamp(NumPoints, UAvaShapeStarDynamicMesh::MinNumPoints, UAvaShapeStarDynamicMesh::MaxNumPoints)
61 Вызывает MarkAllMeshesDirty()
```

<a id="sym-846964"></a>

## UAvaShapeStarDynamicMesh::OnInnerSizeChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeStarDynMesh.cpp, строка 64 · function

```
void UAvaShapeStarDynamicMesh::OnInnerSizeChanged()
```

Передаёт управление MarkAllMeshesDirty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 64–67

```
66 Вызывает MarkAllMeshesDirty()
```

<a id="sym-846965"></a>

## UAvaShapeStarDynamicMesh::GenerateBorderVertices

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeStarDynMesh.cpp, строка 69 · function

```
void UAvaShapeStarDynamicMesh::GenerateBorderVertices(TArray<FVector2D> & BorderVertices)
```

AST · строки 69–90

```
71 Вызывает Super::GenerateBorderVertices(BorderVertices)
73 Объявляет — const FVector2D ZeroRotation = FVector2D(0.f, Size2D.Y / 2.f);
74 Объявляет — const FVector2D ZeroRotationInner = FVector2D(0.f, Size2D.Y * InnerSize / 2.f);
75 Объявляет — const FVector2D VScale = { Size2D.X >= Size2D.Y ? Size2D.X / Size2D.Y : 1.f, Size2D.Y >= Size2D.X ? Size2D.Y / Size2D.X : 1.f };
80 Цикл — for (uint8 SideIdx = 0; SideIdx < NumPoints; ++SideIdx)
82   Объявляет — FVector2D RotatedZero = ZeroRotation.GetRotated((360.f / NumPoints) * -static_cast<float>(SideIdx));
83   Обновляет RotatedZero операцией *= с VScale
84   Вызывает BorderVertices.Add(RotatedZero)
86   Объявляет — FVector2D RotatedZeroInner = ZeroRotationInner.GetRotated((360.f / NumPoints) * -(static_cast<float>(SideIdx) + 0.5f));
87   Обновляет RotatedZeroInner операцией *= с VScale
88   Вызывает BorderVertices.Add(RotatedZeroInner)
```

<a id="sym-846966"></a>

## UAvaShapeStarDynamicMesh::IsMeshVisible

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeStarDynMesh.cpp, строка 92 · function

```
bool UAvaShapeStarDynamicMesh::IsMeshVisible(int32 MeshIndex)
```

AST · строки 92–101

```
94 Выбор ветви — switch (MeshIndex)
96   Ветка MESH_INDEX_PRIMARY
97     Возвращает InnerSize > UE_KINDA_SMALL_NUMBER
98   Ветка default
99     Возвращает true
```

<a id="sym-846967"></a>

## UAvaShapeStarDynamicMesh::CanUpdateMeshInAnyThread

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeStarDynMesh.cpp, строка 103 · function

```
bool UAvaShapeStarDynamicMesh::CanUpdateMeshInAnyThread() const
```

AST · строки 103–106

```
105 Возвращает GetClass() == UAvaShapeStarDynamicMesh::StaticClass()
```

<a id="sym-846968"></a>

## UAvaShapeTorusDynamicMesh::SetNumSides

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeTorusDynMesh.cpp, строка 10 · function

```
void UAvaShapeTorusDynamicMesh::SetNumSides(uint8 InNumSides)
```

AST · строки 10–24

```
12 Если (NumSides == InNumSides)
14   Завершает вызов без значения
17 Если (InNumSides < UAvaShapeTorusDynamicMesh::MinNumSides || InNumSides > UAvaShapeTorusDynamicMesh::MaxNumSides)
19   Завершает вызов без значения
22 Записывает в NumSides значение InNumSides
23 Вызывает OnNumSidesChanged()
```

<a id="sym-846969"></a>

## UAvaShapeTorusDynamicMesh::SetNumSlices

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeTorusDynMesh.cpp, строка 26 · function

```
void UAvaShapeTorusDynamicMesh::SetNumSlices(uint8 InNumSlices)
```

AST · строки 26–40

```
28 Если (NumSlices == InNumSlices)
30   Завершает вызов без значения
33 Если (InNumSlices < UAvaShapeTorusDynamicMesh::MinNumSlices || InNumSlices > UAvaShapeTorusDynamicMesh::MaxNumSlices)
35   Завершает вызов без значения
38 Записывает в NumSlices значение InNumSlices
39 Вызывает OnNumSlicesChanged()
```

<a id="sym-846970"></a>

## UAvaShapeTorusDynamicMesh::SetInnerSize

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeTorusDynMesh.cpp, строка 42 · function

```
void UAvaShapeTorusDynamicMesh::SetInnerSize(float InInnerSize)
```

AST · строки 42–56

```
44 Если (InnerSize == InInnerSize)
46   Завершает вызов без значения
49 Если (InInnerSize < 0.5f || InInnerSize > 0.99f)
51   Завершает вызов без значения
54 Записывает в InnerSize значение InInnerSize
55 Вызывает OnInnerSizeChanged()
```

<a id="sym-846971"></a>

## UAvaShapeTorusDynamicMesh::SetAngleDegree

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeTorusDynMesh.cpp, строка 58 · function

```
void UAvaShapeTorusDynamicMesh::SetAngleDegree(float InAngleDegree)
```

AST · строки 58–72

```
60 Если (AngleDegree == InAngleDegree)
62   Завершает вызов без значения
65 Если (InAngleDegree < 0.f || InAngleDegree > 360.f)
67   Завершает вызов без значения
70 Записывает в AngleDegree значение InAngleDegree
71 Вызывает OnAngleDegreeChanged()
```

<a id="sym-846972"></a>

## UAvaShapeTorusDynamicMesh::SetStartDegree

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeTorusDynMesh.cpp, строка 74 · function

```
void UAvaShapeTorusDynamicMesh::SetStartDegree(float InStartDegree)
```

AST · строки 74–88

```
76 Если (StartDegree == InStartDegree)
78   Завершает вызов без значения
81 Если (InStartDegree < 0.f || InStartDegree > 360.f)
83   Завершает вызов без значения
86 Записывает в StartDegree значение InStartDegree
87 Вызывает OnStartDegreeChanged()
```

<a id="sym-846973"></a>

## UAvaShapeTorusDynamicMesh::PostEditChangeProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeTorusDynMesh.cpp, строка 91 · function

```
void UAvaShapeTorusDynamicMesh::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 91–121

```
93 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
95 Объявляет — static FName NumSidesName = GET_MEMBER_NAME_CHECKED(UAvaShapeTorusDynamicMesh, NumSides);
96 Объявляет — static FName NumSlicesName = GET_MEMBER_NAME_CHECKED(UAvaShapeTorusDynamicMesh, NumSlices);
97 Объявляет — static FName InnerSizeName = GET_MEMBER_NAME_CHECKED(UAvaShapeTorusDynamicMesh, InnerSize);
98 Объявляет — static FName AngleDegreeName = GET_MEMBER_NAME_CHECKED(UAvaShapeTorusDynamicMesh, AngleDegree);
99 Объявляет — static FName StartDegreeName = GET_MEMBER_NAME_CHECKED(UAvaShapeTorusDynamicMesh, StartDegree);
101 Если (PropertyChangedEvent.MemberProperty->GetFName() == NumSidesName)
103   Вызывает OnNumSidesChanged()
105 Иначе
105   Если (PropertyChangedEvent.MemberProperty->GetFName() == NumSlicesName)
107     Вызывает OnNumSlicesChanged()
109   Иначе
109     Если (PropertyChangedEvent.MemberProperty->GetFName() == InnerSizeName)
111       Вызывает OnInnerSizeChanged()
113     Иначе
113       Если (PropertyChangedEvent.MemberProperty->GetFName() == AngleDegreeName)
115         Вызывает OnAngleDegreeChanged()
117       Иначе
117         Если (PropertyChangedEvent.MemberProperty->GetFName() == StartDegreeName)
119           Вызывает OnStartDegreeChanged()
```

<a id="sym-846974"></a>

## UAvaShapeTorusDynamicMesh::RegisterMeshes

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeTorusDynMesh.cpp, строка 124 · function

```
void UAvaShapeTorusDynamicMesh::RegisterMeshes()
```

AST · строки 124–135

```
127 Объявляет — FAvaShapeMeshData StartMesh(MESH_INDEX_START, TEXT("Start"), false);
129 Объявляет — FAvaShapeMeshData EndMesh(MESH_INDEX_END, TEXT("End"), false);
131 Вызывает RegisterMesh(StartMesh)
132 Вызывает RegisterMesh(EndMesh)
134 Вызывает Super::RegisterMeshes()
```

<a id="sym-846975"></a>

## UAvaShapeTorusDynamicMesh::IsMeshVisible

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeTorusDynMesh.cpp, строка 137 · function

```
bool UAvaShapeTorusDynamicMesh::IsMeshVisible(int32 MeshIndex)
```

AST · строки 137–152

```
139 Если (AngleDegree < UE_KINDA_SMALL_NUMBER)
141   Возвращает false
144 Выбор ветви — switch (MeshIndex)
146   Ветка (MESH_INDEX_START)
147   Ветка (MESH_INDEX_END)
148     Возвращает AngleDegree < 360
149   Ветка default
150     Возвращает true
```

<a id="sym-846976"></a>

## UAvaShapeTorusDynamicMesh::CreateStartUVs

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeTorusDynMesh.cpp, строка 154 · function

```
bool UAvaShapeTorusDynamicMesh::CreateStartUVs(FAvaShapeMesh & StartMesh,FAvaShapeMaterialUVParameters & InUseParams)
```

AST · строки 154–175

```
156 Объявляет — const float AngleCircle = -360.f / NumSides;
157 Объявляет — static const FVector2D Multiplier(1, -1);
158 Объявляет — static const FVector2D Initial(0, 0.5);
160 Вызывает StartMesh.UVs.Add(FVector2D(0.5, 0.5))
161 Цикл — for (int32 i = 0; i < NumSides + 1; i++)
163   Объявляет — constexpr float Offset = 0.5;
165   Объявляет — const FVector2D Current = Initial.GetRotated(AngleCircle * i) * Multiplier;
166   Вызывает StartMesh.UVs.Add(FVector2D(Current.X, Current.Y) + Offset)
169 Объявляет — const FVector Axis = FVector(0, 0, 1).RotateAngleAxis(StartDegree, FVector::XAxisVector);
170 Объявляет — const float WSize = Size3D.X;
171 Объявляет — const float HSize = FMath::Sqrt(FMath::Pow(Axis.Y * Size3D.Y, 2) + FMath::Pow(Axis.Z * Size3D.Z, 2));
173 Возвращает ApplyUVsManually(StartMesh) && ApplyUVsTransform(StartMesh, InUseParams, FVector2D(WSize, HSize), FVector2D(0, 0))
```

<a id="sym-846977"></a>

## UAvaShapeTorusDynamicMesh::GenerateStartMeshSections

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeTorusDynMesh.cpp, строка 177 · function

```
bool UAvaShapeTorusDynamicMesh::GenerateStartMeshSections(FAvaShapeMesh & StartMesh)
```

AST · строки 177–225

```
179 Объявляет — const float AngleCircle = 360.f / NumSides;
181 Объявляет — const float InnerRadius = InnerSize * (Size3D.Z / 2.f);
182 Объявляет — const float SliceRadius = (Size3D.Z / 2.f) - InnerRadius;
184 Объявляет — const float ScaleX = Size3D.X / Size3D.Z;
185 Объявляет — const float ScaleY = Size3D.Y / Size3D.Z;
186 Объявляет — const FVector Scale(ScaleX, ScaleY, 1.0f);
188 Объявляет — static const FVector InitialNormal(0, 1, 0);
189 Объявляет — const FVector InitialLocation(0, 0, SliceRadius);
190 Объявляет — const FVector InitialDirection(0, 0, 1);
192 Объявляет — const FVector SliceLoc = InitialLocation.RotateAngleAxis(StartDegree, FVector::XAxisVector);
193 Объявляет — const FVector SliceNormal = InitialNormal.RotateAngleAxis(StartDegree, FVector::XAxisVector);
194 Объявляет — const FVector CircleAxis = FVector::YAxisVector.RotateAngleAxis(StartDegree, FVector::XAxisVector);
195 Объявляет — const FVector SliceDirection = InitialDirection.RotateAngleAxis(StartDegree, FVector::XAxisVector);
198 Объявляет — int32 NextCurIdx = INDEX_NONE;
201 Объявляет — const FAvaShapeCachedVertex3D BaseVertexCached = CacheVertexCreate(StartMesh, (SliceDirection * InnerRadius) * Scale, SliceNormal);
203 Цикл — for (int32 IdxCircle = 0; IdxCircle < NumSides; IdxCircle++)
206   Если (NextCurIdx != INDEX_NONE)
208     Вызывает AddVertex(StartMesh, NextCurIdx)
210   Иначе
212     Объявляет — FVector CurrentLoc = SliceLoc.RotateAngleAxis(AngleCircle * IdxCircle, CircleAxis) + SliceDirection * InnerRadius;
213     Обновляет CurrentLoc операцией *= с Scale
214     Вызывает AddVertexRaw(StartMesh, CurrentLoc, SliceNormal)
217   Вызывает AddVertex(StartMesh, BaseVertexCached)
219   Объявляет — FVector NextLoc = SliceLoc.RotateAngleAxis(AngleCircle * (IdxCircle+1), CircleAxis) + SliceDirection * InnerRadius;
220   Обновляет NextLoc операцией *= с Scale
221   Записывает в NextCurIdx значение AddVertexRaw(StartMesh, NextLoc, SliceNormal)
224 Возвращает true
```

<a id="sym-846978"></a>

## UAvaShapeTorusDynamicMesh::CreateEndUVs

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeTorusDynMesh.cpp, строка 227 · function

```
bool UAvaShapeTorusDynamicMesh::CreateEndUVs(FAvaShapeMesh & EndMesh,FAvaShapeMaterialUVParameters & InUseParams)
```

AST · строки 227–248

```
229 Объявляет — const float AngleCircle = -360.f / NumSides;
230 Объявляет — static const FVector2D Multiplier(1, -1);
231 Объявляет — static const FVector2D Initial(0, 0.5);
233 Вызывает EndMesh.UVs.Add(FVector2D(0.5, 0.5))
234 Цикл — for (int32 i = 0; i < NumSides + 1; i++)
236   Объявляет — constexpr float Offset = 0.5;
238   Объявляет — const FVector2D Current = Initial.GetRotated(AngleCircle * i) * Multiplier;
239   Вызывает EndMesh.UVs.Add(FVector2D(Current.X, Current.Y) + Offset)
242 Объявляет — const FVector Axis = FVector(0, 0, 1).RotateAngleAxis(StartDegree + AngleDegree, FVector::XAxisVector);
243 Объявляет — const float WSize = Size3D.X;
244 Объявляет — const float HSize = FMath::Sqrt(FMath::Pow(Axis.Y * Size3D.Y, 2) + FMath::Pow(Axis.Z * Size3D.Z, 2));
246 Возвращает ApplyUVsManually(EndMesh) && ApplyUVsTransform(EndMesh, InUseParams, FVector2D(WSize, HSize), FVector2D(0, 0))
```

<a id="sym-846979"></a>

## UAvaShapeTorusDynamicMesh::GenerateEndMeshSections

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeTorusDynMesh.cpp, строка 250 · function

```
bool UAvaShapeTorusDynamicMesh::GenerateEndMeshSections(FAvaShapeMesh & EndMesh)
```

AST · строки 250–299

```
252 Объявляет — const float AngleSlice = AngleDegree / NumSlices;
253 Объявляет — const float AngleCircle = 360.f / NumSides;
255 Объявляет — const float InnerRadius = InnerSize * (Size3D.Z / 2.f);
256 Объявляет — const float SliceRadius = (Size3D.Z / 2.f) - InnerRadius;
258 Объявляет — const float ScaleX = Size3D.X / Size3D.Z;
259 Объявляет — const float ScaleY = Size3D.Y / Size3D.Z;
260 Объявляет — const FVector Scale(ScaleX, ScaleY, 1.0f);
262 Объявляет — static const FVector InitialNormal(0, -1, 0);
263 Объявляет — const FVector InitialLocation(0, 0, SliceRadius);
264 Объявляет — const FVector InitialDirection(0, 0, 1);
266 Объявляет — const FVector SliceLoc = InitialLocation.RotateAngleAxis(StartDegree + (AngleSlice * NumSlices), FVector::XAxisVector);
267 Объявляет — const FVector SliceNormal = InitialNormal.RotateAngleAxis(StartDegree + (AngleSlice * NumSlices), FVector::XAxisVector);
268 Объявляет — const FVector CircleAxis = FVector::YAxisVector.RotateAngleAxis(StartDegree + (AngleSlice * NumSlices), FVector::XAxisVector);
269 Объявляет — const FVector SliceDirection = InitialDirection.RotateAngleAxis(StartDegree + (AngleSlice * NumSlices), FVector::XAxisVector);
272 Объявляет — int32 NextCurIdx = INDEX_NONE;
275 Объявляет — const FAvaShapeCachedVertex3D BaseVertexCached = CacheVertexCreate(EndMesh, (SliceDirection * InnerRadius) * Scale, SliceNormal);
277 Цикл — for (int32 IdxCircle = 0; IdxCircle < NumSides; IdxCircle++)
280   Вызывает AddVertex(EndMesh, BaseVertexCached)
282   Если (NextCurIdx != INDEX_NONE)
284     Вызывает AddVertex(EndMesh, NextCurIdx)
286   Иначе
288     Объявляет — FVector CurrentLoc = SliceLoc.RotateAngleAxis(AngleCircle * IdxCircle, CircleAxis) + SliceDirection * InnerRadius;
289     Обновляет CurrentLoc операцией *= с Scale
290     Вызывает AddVertexRaw(EndMesh, CurrentLoc, SliceNormal)
293   Объявляет — FVector NextLoc = SliceLoc.RotateAngleAxis(AngleCircle * (IdxCircle + 1), CircleAxis) + SliceDirection * InnerRadius;
294   Обновляет NextLoc операцией *= с Scale
295   Записывает в NextCurIdx значение AddVertexRaw(EndMesh, NextLoc, SliceNormal)
298 Возвращает true
```

<a id="sym-846980"></a>

## UAvaShapeTorusDynamicMesh::CreateBaseUVs

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeTorusDynMesh.cpp, строка 301 · function

```
bool UAvaShapeTorusDynamicMesh::CreateBaseUVs(FAvaShapeMesh & BaseMesh,FAvaShapeMaterialUVParameters & InUseParams)
```

AST · строки 301–322

```
303 Объявляет — const float FractionSides = (1.f / NumSides);
304 Объявляет — const float FractionSlice = (1.f / NumSlices);
306 Цикл — for (int32 SliceIdx = 0; SliceIdx < NumSlices; SliceIdx++)
308   Цикл — for (int32 SideIdx = 0; SideIdx < NumSides; SideIdx++)
310     Если (SideIdx == 0)
312       Вызывает BaseMesh.UVs.Add(FVector2D(FractionSides * SideIdx, FractionSlice * (SliceIdx + 1)))
313       Вызывает BaseMesh.UVs.Add(FVector2D(FractionSides * SideIdx, FractionSlice * SliceIdx))
315     Вызывает BaseMesh.UVs.Add(FVector2D(FractionSides * (SideIdx + 1), FractionSlice * SliceIdx))
316     Вызывает BaseMesh.UVs.Add(FVector2D(FractionSides * (SideIdx + 1), FractionSlice * (SliceIdx + 1)))
320 Возвращает ApplyUVsManually(BaseMesh) && ApplyUVsTransform(BaseMesh, InUseParams, FVector2D(1), FVector2D(0, 0))
```

<a id="sym-846981"></a>

## UAvaShapeTorusDynamicMesh::GenerateBaseMeshSections

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeTorusDynMesh.cpp, строка 324 · function

```
bool UAvaShapeTorusDynamicMesh::GenerateBaseMeshSections(FAvaShapeMesh & BaseMesh)
```

AST · строки 324–406

```
326 Объявляет — const float AngleSlice = AngleDegree / NumSlices;
327 Объявляет — const float AngleCircle = 360.f / NumSides;
329 Объявляет — const float InnerRadius = InnerSize * (Size3D.Z / 2.f);
330 Объявляет — const float SliceRadius = (Size3D.Z / 2.f) - InnerRadius;
332 Объявляет — const float ScaleX = Size3D.X / Size3D.Z;
333 Объявляет — const float ScaleY = Size3D.Y / Size3D.Z;
334 Объявляет — const FVector Scale(ScaleX, ScaleY, 1.0f);
336 Объявляет — const FVector InitialNormal = FVector(0, 0, 1).RotateAngleAxis(StartDegree, FVector::XAxisVector);
337 Объявляет — const FVector InitialLocation = FVector(0, 0, SliceRadius).RotateAngleAxis(StartDegree, FVector::XAxisVector);
338 Объявляет — const FVector InitialDirection = FVector(0, 0, 1).RotateAngleAxis(StartDegree, FVector::XAxisVector);
339 Объявляет — const FVector InitialCircleAxis = FVector::YAxisVector.RotateAngleAxis(StartDegree, FVector::XAxisVector);
341 Цикл — for (int32 IdxSlice = 0; IdxSlice < NumSlices; IdxSlice++)
343   Объявляет — const float CurSliceAngle = AngleSlice * IdxSlice;
344   Объявляет — const float NextSliceAngle = AngleSlice * (IdxSlice + 1);
346   Объявляет — const FVector SliceLoc = InitialLocation.RotateAngleAxis(CurSliceAngle, FVector::XAxisVector);
347   Объявляет — const FVector SliceNormal = InitialNormal.RotateAngleAxis(CurSliceAngle, FVector::XAxisVector);
348   Объявляет — const FVector CircleAxis = InitialCircleAxis.RotateAngleAxis(CurSliceAngle, FVector::XAxisVector);
350   Объявляет — FVector NextSliceLoc = InitialLocation.RotateAngleAxis(NextSliceAngle, FVector::XAxisVector);
351   Объявляет — FVector NextSliceNormal = InitialNormal.RotateAngleAxis(NextSliceAngle, FVector::XAxisVector);
352   Объявляет — FVector NextCircleAxis = InitialCircleAxis.RotateAngleAxis(NextSliceAngle, FVector::XAxisVector);
354   Объявляет — const FVector SliceDirection = InitialDirection.RotateAngleAxis(CurSliceAngle, FVector::XAxisVector);
355   Объявляет — FVector NextSliceDirection = InitialDirection.RotateAngleAxis(NextSliceAngle, FVector::XAxisVector);
358   Объявляет — int32 NextCurIdx = INDEX_NONE;
360   Объявляет — int32 NextOffIdx = INDEX_NONE;
362   Цикл — for (int32 IdxCircle = 0; IdxCircle < NumSides; IdxCircle++)
364     Объявляет — const float CurCircleAngle = AngleCircle * IdxCircle;
365     Объявляет — const float NextCircleAngle = AngleCircle * (IdxCircle + 1);
367     Если (NextOffIdx != INDEX_NONE)
369       Вызывает AddVertex(BaseMesh, NextOffIdx)
371     Иначе
373       Объявляет — FVector OffsetCircleLoc = NextSliceLoc.RotateAngleAxis(CurCircleAngle, NextCircleAxis) + NextSliceDirection * InnerRadius;
374       Обновляет OffsetCircleLoc операцией *= с Scale
375       Объявляет — const FVector OffsetCircleNormal = NextSliceNormal.RotateAngleAxis(CurCircleAngle, NextCircleAxis);
376       Записывает в NextOffIdx значение AddVertexRaw(BaseMesh, OffsetCircleLoc, OffsetCircleNormal)
379     Если (NextCurIdx != INDEX_NONE)
381       Вызывает AddVertex(BaseMesh, NextCurIdx)
383     Иначе
385       Объявляет — FVector CircleLoc = SliceLoc.RotateAngleAxis(CurCircleAngle, CircleAxis) + SliceDirection * InnerRadius;
386       Обновляет CircleLoc операцией *= с Scale
387       Объявляет — const FVector CircleNormal = SliceNormal.RotateAngleAxis(CurCircleAngle, CircleAxis);
388       Вызывает AddVertexRaw(BaseMesh, CircleLoc, CircleNormal)
391     Объявляет — FVector NextCircleLoc = SliceLoc.RotateAngleAxis(NextCircleAngle, CircleAxis) + SliceDirection * InnerRadius;
392     Обновляет NextCircleLoc операцией *= с Scale
393     Объявляет — const FVector NextCircleNormal = SliceNormal.RotateAngleAxis(NextCircleAngle, CircleAxis);
394     Записывает в NextCurIdx значение AddVertexRaw(BaseMesh, NextCircleLoc, NextCircleNormal)
396     Вызывает AddVertex(BaseMesh, NextOffIdx)
397     Вызывает AddVertex(BaseMesh, NextCurIdx)
398     Объявляет — FVector NextOffsetCircleLoc = NextSliceLoc.RotateAngleAxis(NextCircleAngle, NextCircleAxis) + NextSliceDirection * InnerRadius;
399     Обновляет NextOffsetCircleLoc операцией *= с Scale
400     Объявляет — const FVector NextOffsetCircleNormal = NextSliceNormal.RotateAngleAxis(NextCircleAngle, NextCircleAxis);
401     Записывает в NextOffIdx значение AddVertexRaw(BaseMesh, NextOffsetCircleLoc, NextOffsetCircleNormal)
405 Возвращает true
```

<a id="sym-846982"></a>

## UAvaShapeTorusDynamicMesh::OnNumSidesChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeTorusDynMesh.cpp, строка 408 · function

```
void UAvaShapeTorusDynamicMesh::OnNumSidesChanged()
```

AST · строки 408–412

```
410 Записывает в NumSides значение FMath::Clamp(NumSides, UAvaShapeTorusDynamicMesh::MinNumSides, UAvaShapeTorusDynamicMesh::MaxNumSides)
411 Вызывает MarkAllMeshesDirty()
```

<a id="sym-846983"></a>

## UAvaShapeTorusDynamicMesh::OnNumSlicesChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeTorusDynMesh.cpp, строка 414 · function

```
void UAvaShapeTorusDynamicMesh::OnNumSlicesChanged()
```

AST · строки 414–418

```
416 Записывает в NumSlices значение FMath::Clamp(NumSlices, UAvaShapeTorusDynamicMesh::MinNumSlices, UAvaShapeTorusDynamicMesh::MaxNumSlices)
417 Вызывает MarkAllMeshesDirty()
```

<a id="sym-846984"></a>

## UAvaShapeTorusDynamicMesh::OnInnerSizeChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeTorusDynMesh.cpp, строка 420 · function

```
void UAvaShapeTorusDynamicMesh::OnInnerSizeChanged()
```

Передаёт управление MarkAllMeshesDirty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 420–423

```
422 Вызывает MarkAllMeshesDirty()
```

<a id="sym-846985"></a>

## UAvaShapeTorusDynamicMesh::OnAngleDegreeChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeTorusDynMesh.cpp, строка 425 · function

```
void UAvaShapeTorusDynamicMesh::OnAngleDegreeChanged()
```

Передаёт управление MarkAllMeshesDirty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 425–428

```
427 Вызывает MarkAllMeshesDirty()
```

<a id="sym-846986"></a>

## UAvaShapeTorusDynamicMesh::OnStartDegreeChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeTorusDynMesh.cpp, строка 430 · function

```
void UAvaShapeTorusDynamicMesh::OnStartDegreeChanged()
```

Передаёт управление MarkAllMeshesDirty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 430–433

```
432 Вызывает MarkAllMeshesDirty()
```

<a id="sym-846987"></a>

## UAvaShapeTorusDynamicMesh::CreateUVs

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeTorusDynMesh.cpp, строка 435 · function

```
bool UAvaShapeTorusDynamicMesh::CreateUVs(FAvaShapeMesh & InMesh,FAvaShapeMaterialUVParameters & InParams)
```

AST · строки 435–454

```
437 Если (InMesh.Vertices.Num() == 0)
439   Возвращает false
442 Выбор ветви — switch (InMesh.GetMeshIndex())
444   Ветка MESH_INDEX_PRIMARY
445     Возвращает CreateBaseUVs(InMesh, InParams)
446   Ветка MESH_INDEX_START
447     Возвращает CreateStartUVs(InMesh, InParams)
448   Ветка MESH_INDEX_END
449     Возвращает CreateEndUVs(InMesh, InParams)
450   Ветка default
450     Операция — ;
453 Возвращает Super::CreateUVs(InMesh, InParams)
```

<a id="sym-846988"></a>

## UAvaShapeTorusDynamicMesh::CanUpdateMeshInAnyThread

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeTorusDynMesh.cpp, строка 456 · function

```
bool UAvaShapeTorusDynamicMesh::CanUpdateMeshInAnyThread() const
```

AST · строки 456–459

```
458 Возвращает GetClass() == UAvaShapeTorusDynamicMesh::StaticClass()
```

<a id="sym-846989"></a>

## UAvaShapeTorusDynamicMesh::CreateMesh

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/DynamicMeshes/AvaShapeTorusDynMesh.cpp, строка 461 · function

```
bool UAvaShapeTorusDynamicMesh::CreateMesh(FAvaShapeMesh & InMesh)
```

AST · строки 461–480

```
463 Если (!Super::CreateMesh(InMesh))
465   Возвращает false
468 Выбор ветви — switch (InMesh.GetMeshIndex())
470   Ветка MESH_INDEX_PRIMARY
471     Возвращает GenerateBaseMeshSections(InMesh)
472   Ветка MESH_INDEX_START
473     Возвращает GenerateStartMeshSections(InMesh)
474   Ветка MESH_INDEX_END
475     Возвращает GenerateEndMeshSections(InMesh)
476   Ветка default
476     Операция — ;
479 Возвращает true
```

<a id="sym-846990"></a>

## UE::Ava::Private::FShapeRectCornerChannelMetaData::FShapeRectCornerChannelMetaData

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/Sequencer/MovieScene/MovieSceneAvaShapeRectCornerSection.cpp, строка 17 · function

```
UE::Ava::Private::FShapeRectCornerChannelMetaData::FShapeRectCornerChannelMetaData()
```

AST · строки 17–33

```
19 Вызывает BevelSizeMetaData.SetIdentifiers("BevelSize", LOCTEXT("BevelSize", "BevelSize"))
20 Записывает в BevelSizeMetaData.SubPropertyPath значение BevelSizeMetaData.Name
21 Записывает в BevelSizeMetaData.SortOrder значение 0
22 Записывает в BevelSizeMetaData.bCanCollapseToTrack значение false
24 Вызывает BevelSubdivisionsMetaData.SetIdentifiers("BevelSubdivisions", LOCTEXT("BevelSubdivisions", "BevelSubdivisions"))
25 Записывает в BevelSubdivisionsMetaData.SubPropertyPath значение BevelSubdivisionsMetaData.Name
26 Записывает в BevelSubdivisionsMetaData.SortOrder значение 1
27 Записывает в BevelSubdivisionsMetaData.bCanCollapseToTrack значение false
29 Вызывает TypeMetaData.SetIdentifiers("Type", LOCTEXT("Type", "Type"))
30 Записывает в TypeMetaData.SubPropertyPath значение TypeMetaData.Name
31 Записывает в TypeMetaData.SortOrder значение 2
32 Записывает в TypeMetaData.bCanCollapseToTrack значение true
```

<a id="sym-846991"></a>

## UMovieSceneAvaShapeRectCornerSection::UMovieSceneAvaShapeRectCornerSection

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/Sequencer/MovieScene/MovieSceneAvaShapeRectCornerSection.cpp, строка 42 · function

```
UMovieSceneAvaShapeRectCornerSection::UMovieSceneAvaShapeRectCornerSection(const FObjectInitializer & ObjectInitializer)
```

AST · строки 42–69

```
43 Инициализирует — : Super(ObjectInitializer)
45 Вызывает EvalOptions.EnableAndSetCompletionMode(GetLinkerCustomVersion(FSequencerObjectVersion::GUID) < FSequencerObjectVersion::WhenFinishedDefaultsToProjectDefault ? EMovieSceneCompletionMode::RestoreState : EMovieSceneCompletionMode::ProjectDefault)
49 Записывает в BlendType значение EMovieSceneBlendType::Absolute
51 Вызывает Type.SetEnum(StaticEnum<EAvaShapeCornerType>())
54 Объявляет — FMovieSceneChannelProxyData Channels;
56 Ветка препроцессора — #if WITH_EDITOR
57   Объявляет — using namespace UE::Ava::Private;
58   Объявляет — static const FShapeRectCornerChannelMetaData MetaData;
59   Вызывает Channels.Add(BevelSize, MetaData.BevelSizeMetaData, TMovieSceneExternalValue<float>())
60   Вызывает Channels.Add(BevelSubdivisions, MetaData.BevelSubdivisionsMetaData, TMovieSceneExternalValue<uint8>())
61   Вызывает Channels.Add(Type, MetaData.TypeMetaData, TMovieSceneExternalValue<uint8>())
62   Ветка препроцессора — #else
63     Вызывает Channels.Add(BevelSize)
64     Вызывает Channels.Add(BevelSubdivisions)
65     Вызывает Channels.Add(Type)
68 Записывает в ChannelProxy значение MakeShared<FMovieSceneChannelProxy>(MoveTemp(Channels))
```

<a id="sym-846992"></a>

## UE::MovieScene::MultiChannelFromData

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/Sequencer/MovieScene/MovieSceneAvaShapeRectCornerSectionTemplate.cpp, строка 8 · function

```
void UE::MovieScene::MultiChannelFromData(const FAvaShapeRectangleCornerSettings & In,FMultiChannelShapeRectCorner & Out)
```

Границы Ctags · строки 8–14

```
11 Записывает в Out.BevelSize значение { In.BevelSize }
12 Записывает в Out.BevelSubdivisions значение In.BevelSubdivisions
13 Записывает в Out.Type значение In.Type
```

<a id="sym-846993"></a>

## UE::MovieScene::ResolveChannelsToData

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/Sequencer/MovieScene/MovieSceneAvaShapeRectCornerSectionTemplate.cpp, строка 16 · function

```
void UE::MovieScene::ResolveChannelsToData(const FMultiChannelShapeRectCorner & In,FAvaShapeRectangleCornerSettings & Out)
```

Границы Ctags · строки 16–22

```
19 Записывает в Out.BevelSize значение In[0]
20 Записывает в Out.BevelSubdivisions значение In.BevelSubdivisions
21 Записывает в Out.Type значение In.Type
```

<a id="sym-846994"></a>

## UE::MovieScene::BlendValue

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/Sequencer/MovieScene/MovieSceneAvaShapeRectCornerSectionTemplate.cpp, строка 24 · function

```
void UE::MovieScene::BlendValue(FBlendableShapeRectCorner & OutBlend,const FMultiChannelShapeRectCorner & InValue,float Weight,EMovieSceneBlendType BlendType,TMovieSceneInitialValueStore<FAvaShapeRectangleCornerSettings> & InitialValueStore)
```

Границы Ctags · строки 24–52

```
30 Если (BlendType == EMovieSceneBlendType::Absolute || BlendType == EMovieSceneBlendType::Relative)
32   Если (BlendType == EMovieSceneBlendType::Relative)
34     Объявляет — const FAvaShapeRectangleCornerSettings InitialValue = InitialValueStore.GetInitialValue();
35     Вызывает OutBlend.Absolute.BevelSize.Set(0, (InitialValue.BevelSize + InValue.BevelSize.Get(0, 0.f)) * Weight)
37   Иначе
39     Вызывает OutBlend.Absolute.BevelSize.Set(0, InValue.BevelSize.Get(0, 0.f) * Weight)
42   Записывает в OutBlend.AbsoluteWeights[0] значение OutBlend.AbsoluteWeights[0] + Weight
43   Записывает в OutBlend.Absolute.BevelSubdivisions значение InValue.BevelSubdivisions
44   Записывает в OutBlend.Absolute.Type значение InValue.Type
46 Иначе
46   Если (BlendType == EMovieSceneBlendType::Additive)
48     Вызывает OutBlend.Additive.BevelSize.Set(0, InValue.BevelSize.Get(0, 0.f) * Weight)
49     Записывает в OutBlend.Additive.BevelSubdivisions значение InValue.BevelSubdivisions
50     Записывает в OutBlend.Additive.Type значение InValue.Type
```

<a id="sym-846995"></a>

## GetBlendingDataType

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/Sequencer/MovieScene/MovieSceneAvaShapeRectCornerSectionTemplate.cpp, строка 54 · function

```
FMovieSceneAnimTypeID GetBlendingDataType()
```

AST · строки 54–58

```
56 Объявляет — static FMovieSceneAnimTypeID TypeID = FMovieSceneAnimTypeID::Unique();
57 Возвращает TypeID
```

<a id="sym-846996"></a>

## FMovieSceneAvaShapeRectCornerSectionTemplate::FMovieSceneAvaShapeRectCornerSectionTemplate

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/Sequencer/MovieScene/MovieSceneAvaShapeRectCornerSectionTemplate.cpp, строка 60 · function

```
FMovieSceneAvaShapeRectCornerSectionTemplate::FMovieSceneAvaShapeRectCornerSectionTemplate(const UMovieSceneAvaShapeRectCornerSection & Section,const UMovieScenePropertyTrack & Track)
```

AST · строки 60–68

```
62 Инициализирует — : FMovieScenePropertySectionTemplate(Track.GetPropertyName(), Track.GetPropertyPath().ToString()) , BlendType(Section.GetBlendType().Get())
65 Записывает в BevelSize значение Section.BevelSize
66 Записывает в BevelSubdivisions значение Section.BevelSubdivisions
67 Записывает в Type значение Section.Type
```

<a id="sym-846997"></a>

## FMovieSceneAvaShapeRectCornerSectionTemplate::Evaluate

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/Sequencer/MovieScene/MovieSceneAvaShapeRectCornerSectionTemplate.cpp, строка 70 · function

```
void FMovieSceneAvaShapeRectCornerSectionTemplate::Evaluate(const FMovieSceneEvaluationOperand & Operand,const FMovieSceneContext & Context,const FPersistentEvaluationData & PersistentData,FMovieSceneExecutionTokens & ExecutionTokens) const
```

AST · строки 70–110

```
75 Объявляет — using namespace UE::MovieScene;
77 Объявляет — const FFrameTime Time = Context.GetTime();
79 Объявляет — FMultiChannelShapeRectCorner RectCorner;
81 Объявляет — float BevelSizeValue;
82 Если (BevelSize.Evaluate(Time, BevelSizeValue))
84   Вызывает RectCorner.BevelSize.Set(0, BevelSizeValue)
87 Объявляет — uint8 BevelSubdivisionsValue;
88 Если (BevelSubdivisions.Evaluate(Time, BevelSubdivisionsValue))
90   Записывает в RectCorner.BevelSubdivisions значение BevelSubdivisionsValue
93 Объявляет — uint8 TypeValue;
94 Если (Type.Evaluate(Time, TypeValue))
96   Записывает в RectCorner.Type значение static_cast<EAvaShapeCornerType>(TypeValue)
99 Если (!RectCorner.BevelSize.IsEmpty())
101   Объявляет — const FMovieSceneBlendingActuatorID ActuatorTypeID = EnsureActuator<FAvaShapeRectangleCornerSettings>(ExecutionTokens.GetBlendingAccumulator());
104   Объявляет — const float Weight = EvaluateEasing(Context.GetTime());
105   Вызывает ExecutionTokens.BlendToken(ActuatorTypeID , TBlendableToken<FAvaShapeRectangleCornerSettings>(RectCorner , BlendType , Weight))
```

<a id="sym-846998"></a>

## UE::MovieScene::FMultiChannelShapeRectCorner::FMultiChannelShapeRectCorner

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/Sequencer/MovieScene/MovieSceneAvaShapeRectCornerSectionTemplate.h, строка 15 · prototype

```
UE::MovieScene::FMultiChannelShapeRectCorner::FMultiChannelShapeRectCorner()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-846999"></a>

## UE::MovieScene::FMultiChannelShapeRectCorner::operator []

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/Sequencer/MovieScene/MovieSceneAvaShapeRectCornerSectionTemplate.h, строка 17 · function

```
float UE::MovieScene::FMultiChannelShapeRectCorner::operator [](int32 Index) const
```

Возвращает результат индексирования BevelSize значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа BevelSize.

AST · строки 17–20

```
19 Возвращает BevelSize[Index]
```

<a id="sym-847000"></a>

## UE::MovieScene::MultiChannelFromData

Plugins/VirtualProduction/Avalanche/Source/AvalancheShapes/Private/Sequencer/MovieScene/MovieSceneAvaShapeRectCornerSectionTemplate.h, строка 27 · prototype

```
void UE::MovieScene::MultiChannelFromData(const FAvaShapeRectangleCornerSettings & In,FMultiChannelShapeRectCorner & Out)
```

[Разбор связанной реализации](symbols-0847.md#sym-846992)

