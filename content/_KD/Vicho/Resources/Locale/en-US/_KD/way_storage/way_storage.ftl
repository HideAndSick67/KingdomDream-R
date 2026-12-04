kd-way-storage-default-name = Way storage #{ $number }
kd-way-storage-examine = Name: [color=yellow]{ $name }[/color]

kd-way-storage-slot = Weapon and armor slot

kd-way-storage-busy = That storage is already linked to another one.
kd-way-storage-message-cooldown = The device is not ready to relay another message yet.
kd-way-storage-accept-wait = The contents have just changed. Check them and press again.
kd-way-storage-mob-inside = There is a creature inside. The device cannot move the living.
kd-way-storage-gear-to-slots = Weapons and armor go into the slots.
kd-way-storage-slot-gear-only = Only a weapon or armor fits into a slot.
kd-way-storage-gear-hidden = There is a weapon or armor inside: it cannot go into the grid.
kd-way-storage-pay-no-coins = Take coins in your hand.
kd-way-storage-pay-not-enough = Not enough coins: { $price } coppers are required.
kd-way-storage-cancel-changed = The contents changed, the agreement is cancelled.
kd-way-storage-cancel-timeout = The payment time ran out, the agreement is cancelled.
kd-way-storage-cancel-disconnect = The link was broken, the agreement is cancelled.
kd-way-storage-exchanged = The shipment is complete.

kd-way-storage-window-title = Way storage
kd-way-storage-window-rename = Rename
kd-way-storage-window-name-placeholder = Storage name
kd-way-storage-window-message = Send message
kd-way-storage-window-message-cooldown = Send message ({ $seconds })
kd-way-storage-window-message-placeholder = Message text
kd-way-storage-window-send = Send
kd-way-storage-window-select-target = Select target
kd-way-storage-window-no-targets = There are no other storages.
kd-way-storage-window-target-free = { $name } (free)
kd-way-storage-window-target-busy = { $name } (busy)
kd-way-storage-window-target-current = { $name } (linked)
kd-way-storage-window-disconnect = Disconnect
kd-way-storage-window-accept = Accept the agreement
kd-way-storage-window-withdraw = Withdraw consent
kd-way-storage-window-agreement = You: { $own ->
        [yes] yes
       *[no] no
    }, recipient: { $partner ->
        [yes] yes
       *[no] no
    }
kd-way-storage-window-pay = Pay for shipping ({ $price })
kd-way-storage-window-status-payment = Waiting for payment: { $seconds } s
kd-way-storage-window-status-exchange = Sending in { $seconds } s
kd-way-storage-window-no-partner = No target selected
kd-way-storage-window-slot-empty = Empty slot: weapon or armor
