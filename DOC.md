# General Software Architecture

## Events

Each instance of mousehop can emit and receive events, where
an event is either a mouse or keyboard event for now.

The general Architecture is shown in the following flow chart:
```mermaid
graph TD
    A[Wayland Backend] -->|WaylandEvent| D{Input}
    B[X11 Backend] -->|X11Event| D{Input}
    C[Windows Backend] -->|WindowsEvent| D{Input}
    D -->|Abstract Event| E[Emitter]
    E -->|Udp Event| F[Receiver]
    F -->|Abstract Event| G{Dispatcher}
    G -->|Wayland Event| H[Wayland Backend]
    G -->|X11 Event| I[X11 Backend]
    G -->|Windows Event| J[Windows Backend]
```

### Input
The input component is responsible for translating inputs from a given backend
to a standardized format and passing them to the event emitter.

#### macOS 上用 UU 远程接管本机

跨屏后，Mousehop 收到可识别为 UU 远程发出的鼠标事件时，会立即显示本机光标，
把这次事件留给本机，并通过 `AutoRelease` 通知对端结束转发、释放按键。
UU 的移动触及屏幕边缘也不会启动跨屏。用实体鼠标再次跨屏即可恢复转发。
识别依赖 macOS 提供的事件来源进程号和 UU 可执行文件路径。
如果系统没有提供可识别的来源，Mousehop 会沿用原有的转发规则。

双机复测时，两端各打开一个可选中文字的窗口，按以下步骤检查。

1. 从甲机跨到乙机，不移回。用 UU 控制甲机，单击定位、按住拖选、松开后再移动。
   甲机应停止拖选，乙机的插入点和选区应保持不变。甲机日志应出现一次“UU 鼠标接管本机”。
2. 用 UU 在甲机移到跨屏边缘，确认光标仍在甲机。用实体鼠标从两端分别跨屏、输入文字并移回。
3. 在跨屏转发期间按住 Shift 或鼠标左键，断开连接后松开，重新连接。
   检查两端都能正常单击、输入小写字母和再次跨屏。

### Emitter
The event emitter serializes events and sends them over the network
to the correct client.

### Receiver
The receiver receives events over the network and deserializes them into
the standardized event format.

### Dispatcher
The dispatcher component takes events from the event receiver and passes them
to the correct backend corresponding to the type of client.


## Requests

// TODO this currently works differently

Aside from events, requests can be sent via a simple protocol.
For this, a simple tcp server is listening on the same port as the udp
event receiver and accepts requests for connecting to a device or to
request the keymap of a device.

```mermaid
sequenceDiagram
    Alice->>+Bob: Request Connection (secret)
    Bob-->>-Alice: Ack (Keyboard Layout)
```

## Problems
The general Idea is to have a bidirectional connection by default, meaning
any connected device can not only receive events but also send events back.

This way when connecting e.g. a PC to a Laptop, either device can be used
to control the other.

It needs to be ensured, that whenever a device is controlled the controlled
device does not transmit the events back to the original sender.
Otherwise events are multiplied and either one of the instances crashes.

To keep the implementation of input backends simple this needs to be handled
on the server level.

## Device State - Active and Inactive
To solve this problem, each device can be in exactly two states:

Either events are sent or received.

This ensures that
- a) Events can never result in a feedback loop.
- b) As soon as a virtual input enters another client, mousehop will stop receiving events,
which ensures clients can only be controlled directly and not indirectly through other clients.

