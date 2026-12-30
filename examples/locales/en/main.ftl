greeting = Hello, { $name }!
unread =
    { $count ->
        [one] { $count } unread message
       *[other] { $count } unread messages
    }
command-start = Start over
