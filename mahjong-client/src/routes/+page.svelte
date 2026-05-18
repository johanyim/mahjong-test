<script lang="ts">
const URL = "http://localhost:3000/create_room";


let roomid = $state(null);





async function createRoom() {
    await fetch(URL, {method: "POST"})
        .then((response) => response.json())
        .then((res) => {roomid = res; console.log(res)})

}


</script>



<div>
<button onclick={createRoom}>
Create Room
</button>
</div>

<pre>{roomid}</pre>


<div><a href="/dk9120e">GOTO dk9120e</a></div>


<div><a href="/bacsd5d">GOTO bacsd5d</a></div>

