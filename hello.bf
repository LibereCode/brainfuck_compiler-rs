# vim: ts=8 sw=8 sts=8 noexpandtab
[
	This will be skipped because of brackets above/below.
	So the special characters inside will never be used: ,.[]<>+-

	Will print "Hello, World!"
	72H 101e 108l 111o 44, 32<␠> 87W 111o 113r 108l 100d 33! 10<␤>
]

++++			#0 == 3
[
	>
	+++		#1 == 3
	[
		>+++	#2 == 36
		>++++++	#3 == 72
		>++++++++ #4 == 96
		>+++++++++#5 == 108
		<<<
		<-
	]
	<-
]
>>>.					H	#3
>+++++.			e	#4
>..			ll	#5
+++.			o	#5
<<<++++++++.		󰸣	#2
------------.		␠	#2
>+++++++++++++++.	W	#3
>>.			o	#5
+++.			r	#5
------.			l	#5
<-.			d	#4
<<+.			!	#2
<++++++++++.		␤	#1

Hello󰸣 World!
